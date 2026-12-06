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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_6`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    pub fn f_a16a8a18d3fb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l1 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = 203i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l1;
                    s_i32_1 = 616i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l1;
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
            l2 = s_i32_0;
            s_i32_0 = l0;
            l3 = s_i32_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l4 = s_i32_0;
            s_i32_0 = l4;
            s_i32_1 = l4;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = l2;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l4;
            s_i32_1 = l3;
            ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
            s_i32_0 = l4;
        } else {
            s_i32_0 = l0;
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
        }
    }
    l7 = s_i32_0;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_ef4eaf847aa4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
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
    l2 = s_i32_0;
    s_i32_0 = l2;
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
    s_i32_0 = l2;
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
    s_i32_0 = l2;
    s_i32_1 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l2;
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
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host);
                vm.exit_call();
                let __t5 = __call_res?;
                s_i32_0 = __t5;
                l8 = s_i32_0;
                s_i32_0 = l8;
                s_i32_1 = 261i32;
                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = l8;
                        s_i32_1 = 255i32;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = l8;
                                s_i32_1 = 2239i32;
                                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l2;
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
                s_i32_0 = l2;
                s_i32_1 = l7;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                __call_res?;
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
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l9 = s_i32_0;
    s_i32_0 = l9;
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
const FN_165_CALLEES: &[usize] = &[0usize];
const FN_166_CALLEES: &[usize] = &[0usize];
const FN_167_CALLEES: &[usize] = &[0usize];
const FN_168_CALLEES: &[usize] = &[0usize];
const FN_169_CALLEES: &[usize] = &[0usize];
const FN_170_CALLEES: &[usize] = &[0usize];
const FN_171_CALLEES: &[usize] = &[0usize, 162usize, 163usize, 164usize];
const FN_172_CALLEES: &[usize] = &[0usize, 62usize];
const FN_173_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_174_GLOBALS: &[usize] = &[24usize];
const FN_174_CALLEES: &[usize] = &[0usize, 60usize, 2usize, 9usize];
const FN_175_CALLEES: &[usize] = &[0usize, 166usize];
const FN_176_CALLEES: &[usize] = &[0usize];
const FN_177_CALLEES: &[usize] = &[0usize];
const FN_178_CALLEES: &[usize] = &[0usize, 166usize];
const FN_179_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_180_GLOBALS: &[usize] = &[24usize];
const FN_180_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 9usize];
const FN_181_CALLEES: &[usize] = &[0usize, 1usize];
const FN_182_CALLEES: &[usize] = &[0usize, 166usize];
const FN_183_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 165usize, 166usize, 2usize, 162usize, 163usize, 166usize, 1usize, 0usize, 169usize];
const FN_184_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 25usize, 165usize, 1usize, 164usize, 166usize, 167usize, 0usize, 32usize, 2usize, 168usize, 154usize, 13usize, 59usize, 1usize];
const FN_185_GLOBALS: &[usize] = &[14usize];
const FN_185_CALLEES: &[usize] = &[0usize, 1usize, 10usize, 166usize, 32usize, 0usize, 2usize];
const FN_186_CALLEES: &[usize] = &[0usize, 7usize, 10usize, 3usize, 0usize, 0usize, 169usize];
const FN_187_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 169usize];
const FN_188_CALLEES: &[usize] = &[0usize, 63usize];
const FN_189_CALLEES: &[usize] = &[0usize, 64usize, 1usize, 155usize, 154usize, 1usize];
const FN_190_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 26usize, 63usize, 1usize];
const FN_191_CALLEES: &[usize] = &[0usize, 26usize, 63usize, 166usize, 1usize, 5usize, 67usize, 7usize, 169usize, 155usize, 170usize, 169usize, 167usize, 3usize];
const FN_192_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 166usize, 26usize, 63usize, 13usize, 169usize, 2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 26usize, 63usize, 166usize, 7usize, 1usize, 169usize, 10usize, 3usize];
const FN_194_CALLEES: &[usize] = &[0usize, 1usize, 166usize, 26usize, 63usize, 60usize, 58usize, 7usize, 169usize, 155usize, 170usize, 3usize];
const FN_195_CALLEES: &[usize] = &[0usize, 26usize, 70usize, 1usize];
const FN_196_CALLEES: &[usize] = &[0usize, 26usize, 63usize, 1usize];
const FN_197_CALLEES: &[usize] = &[0usize, 63usize, 62usize, 166usize];
const FN_198_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 62usize, 2usize, 6usize, 4usize, 25usize, 167usize, 154usize, 169usize, 2usize, 169usize];
const FN_199_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_200_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 62usize, 2usize, 63usize, 169usize];
const FN_201_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 62usize, 2usize, 25usize, 65usize, 63usize, 60usize, 169usize];
const FN_202_CALLEES: &[usize] = &[0usize, 71usize, 62usize, 166usize];
const FN_203_GLOBALS: &[usize] = &[14usize];
const FN_203_CALLEES: &[usize] = &[0usize, 153usize, 62usize, 57usize, 166usize, 13usize, 2usize, 12usize, 9usize, 154usize, 1usize, 33usize, 2usize, 22usize, 169usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_205_CALLEES: &[usize] = &[0usize, 166usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 169usize];
const FN_206_CALLEES: &[usize] = &[0usize, 10usize, 3usize, 168usize, 0usize, 155usize, 154usize, 64usize, 1usize, 33usize, 170usize, 169usize];
const FN_207_CALLEES: &[usize] = &[0usize, 25usize, 165usize, 164usize, 166usize, 167usize];
const FN_208_CALLEES: &[usize] = &[0usize, 59usize];
const FN_209_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 26usize, 2usize, 1usize, 169usize, 2usize, 11usize, 172usize];
const FN_210_CALLEES: &[usize] = &[0usize, 166usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 169usize];
const FN_211_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 3usize];
const FN_212_CALLEES: &[usize] = &[0usize, 11usize, 166usize];
const FN_213_CALLEES: &[usize] = &[0usize, 64usize];
const FN_214_CALLEES: &[usize] = &[0usize, 26usize, 63usize, 1usize, 1usize, 8usize];
const FN_215_CALLEES: &[usize] = &[0usize];
const FN_216_CALLEES: &[usize] = &[0usize, 82usize, 13usize, 2usize, 1usize, 2usize, 169usize, 1usize, 11usize, 174usize, 166usize];
const FN_217_CALLEES: &[usize] = &[0usize, 107usize];
const FN_218_CALLEES: &[usize] = &[0usize, 171usize];
const FN_219_GLOBALS: &[usize] = &[3usize];
const FN_219_CALLEES: &[usize] = &[0usize, 68usize, 171usize, 66usize, 166usize, 81usize];
const FN_220_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 63usize, 1usize, 2usize, 62usize, 2usize, 11usize, 4usize, 169usize];
const FN_221_GLOBALS: &[usize] = &[3usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 63usize, 1usize, 166usize, 2usize, 2usize, 11usize, 4usize, 169usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 1usize, 26usize, 63usize];
const FN_223_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 63usize, 1usize, 11usize, 2usize, 8usize, 166usize, 169usize];
const FN_224_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 169usize];
const FN_225_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 26usize, 63usize, 1usize, 83usize, 0usize, 0usize, 2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 63usize];
const FN_227_CALLEES: &[usize] = &[0usize, 76usize, 166usize, 12usize, 9usize, 36usize];
const FN_228_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_229_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 34usize, 75usize];
const FN_230_CALLEES: &[usize] = &[0usize, 46usize, 75usize, 166usize];
const FN_231_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 24usize, 75usize];
const FN_232_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 75usize];
const FN_233_CALLEES: &[usize] = &[0usize, 76usize, 166usize, 12usize];
const FN_234_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_235_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_236_CALLEES: &[usize] = &[0usize, 84usize, 166usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 166usize];
const FN_239_CALLEES: &[usize] = &[0usize];
const FN_240_CALLEES: &[usize] = &[0usize, 66usize, 166usize];
const FN_241_CALLEES: &[usize] = &[0usize, 68usize];
const FN_242_CALLEES: &[usize] = &[0usize, 84usize, 166usize, 103usize, 175usize, 3usize, 104usize, 80usize];
const FN_243_CALLEES: &[usize] = &[0usize, 77usize, 105usize];
const FN_244_CALLEES: &[usize] = &[0usize, 166usize, 3usize, 104usize, 175usize, 80usize];
const FN_245_CALLEES: &[usize] = &[0usize, 77usize, 106usize];
const FN_246_CALLEES: &[usize] = &[0usize, 166usize, 75usize, 13usize, 3usize, 2usize, 169usize, 107usize];
const FN_247_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 75usize, 13usize, 11usize, 26usize, 34usize, 2usize, 25usize, 169usize, 107usize];
const FN_248_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 76usize, 153usize, 9usize, 11usize, 9usize];
const FN_249_CALLEES: &[usize] = &[0usize, 7usize, 166usize, 76usize, 153usize, 9usize, 11usize, 24usize, 75usize, 10usize, 3usize];
const FN_250_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 166usize, 2usize, 169usize];
const FN_251_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 76usize, 13usize, 11usize, 36usize, 27usize, 24usize];
const FN_252_CALLEES: &[usize] = &[0usize, 166usize, 7usize, 76usize, 10usize, 12usize, 36usize, 9usize, 0usize, 9usize];
const FN_253_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 4usize, 2usize, 169usize];
const FN_254_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 2usize, 169usize];
const FN_255_CALLEES: &[usize] = &[0usize, 7usize, 76usize, 166usize, 11usize, 11usize, 3usize, 169usize];
const FN_256_CALLEES: &[usize] = &[0usize, 26usize, 166usize];
const FN_257_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_258_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 169usize];
const FN_259_CALLEES: &[usize] = &[0usize, 76usize, 166usize, 10usize, 7usize, 3usize, 110usize, 5usize, 169usize, 36usize];
const FN_260_CALLEES: &[usize] = &[0usize, 166usize, 153usize, 7usize, 11usize, 26usize, 11usize, 3usize, 25usize, 169usize, 1usize];
const FN_261_GLOBALS: &[usize] = &[31usize, 30usize];
const FN_261_CALLEES: &[usize] = &[0usize, 76usize, 10usize, 12usize];
const FN_262_CALLEES: &[usize] = &[0usize, 76usize, 0usize];
const FN_263_GLOBALS: &[usize] = &[23usize];
const FN_263_CALLEES: &[usize] = &[0usize, 63usize, 58usize, 76usize, 113usize];
const FN_264_GLOBALS: &[usize] = &[31usize, 30usize];
const FN_264_CALLEES: &[usize] = &[0usize, 10usize, 12usize];
const FN_265_CALLEES: &[usize] = &[0usize, 1usize, 162usize, 163usize, 164usize];
const FN_266_CALLEES: &[usize] = &[0usize, 173usize];
const FN_267_CALLEES: &[usize] = &[0usize, 153usize];
const FN_268_CALLEES: &[usize] = &[0usize, 118usize];
const FN_269_CALLEES: &[usize] = &[0usize, 0usize];
const FN_270_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 114usize];
const FN_271_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 166usize, 114usize, 13usize, 4usize, 2usize, 169usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 25usize, 166usize];
const FN_273_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_274_CALLEES: &[usize] = &[0usize, 13usize, 89usize, 2usize, 169usize];
const FN_275_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 166usize, 2usize, 173usize, 169usize];
const FN_276_CALLEES: &[usize] = &[0usize, 13usize, 63usize, 166usize, 2usize, 169usize];
const FN_277_CALLEES: &[usize] = &[0usize, 3usize, 166usize, 173usize, 7usize, 76usize, 11usize, 13usize, 11usize, 3usize, 169usize];
const FN_278_CALLEES: &[usize] = &[0usize, 166usize, 116usize];
const FN_279_CALLEES: &[usize] = &[0usize, 63usize];
const FN_280_CALLEES: &[usize] = &[0usize, 9usize, 52usize];
const FN_281_CALLEES: &[usize] = &[0usize, 9usize, 53usize];
const FN_282_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_283_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_284_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_285_GLOBALS: &[usize] = &[23usize];
const FN_285_CALLEES: &[usize] = &[0usize, 63usize, 54usize];
const FN_286_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_287_CALLEES: &[usize] = &[0usize, 10usize, 166usize, 176usize];
const FN_288_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_289_GLOBALS: &[usize] = &[23usize, 29usize];
const FN_289_CALLEES: &[usize] = &[0usize, 63usize, 58usize, 76usize, 10usize];
const FN_290_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_291_CALLEES: &[usize] = &[0usize, 63usize];
const FN_292_GLOBALS: &[usize] = &[23usize];
const FN_292_CALLEES: &[usize] = &[0usize, 63usize, 55usize];
const FN_293_CALLEES: &[usize] = &[0usize, 7usize, 76usize, 166usize, 11usize, 11usize, 3usize, 169usize, 1usize, 164usize, 10usize, 118usize, 103usize];
const FN_294_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 170usize, 116usize, 76usize, 113usize];
const FN_295_GLOBALS: &[usize] = &[23usize];
const FN_295_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 2usize, 0usize, 102usize, 58usize, 101usize];
const FN_296_GLOBALS: &[usize] = &[23usize];
const FN_296_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 116usize, 170usize, 58usize, 13usize, 2usize, 169usize];
const FN_297_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 116usize, 0usize, 173usize, 3usize, 13usize, 2usize, 169usize];
const FN_298_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_299_GLOBALS: &[usize] = &[23usize];
const FN_299_CALLEES: &[usize] = &[0usize, 63usize, 166usize, 0usize, 173usize];
const FN_300_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 166usize];
const FN_301_GLOBALS: &[usize] = &[23usize];
const FN_301_CALLEES: &[usize] = &[0usize, 63usize];
const FN_302_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 63usize];
const FN_303_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 131usize];
const FN_304_CALLEES: &[usize] = &[0usize, 7usize, 76usize, 141usize, 3usize, 9usize, 142usize, 119usize, 169usize];
const FN_305_GLOBALS: &[usize] = &[34usize, 36usize, 35usize];
const FN_305_CALLEES: &[usize] = &[0usize, 11usize, 10usize, 12usize];
const FN_306_CALLEES: &[usize] = &[0usize, 170usize, 166usize];
const FN_307_CALLEES: &[usize] = &[0usize, 166usize, 160usize];
const FN_308_CALLEES: &[usize] = &[0usize, 121usize, 143usize];
const FN_309_CALLEES: &[usize] = &[0usize, 78usize, 166usize, 176usize, 116usize, 10usize, 66usize, 170usize, 74usize];
const FN_310_GLOBALS: &[usize] = &[33usize];
const FN_310_CALLEES: &[usize] = &[0usize, 13usize, 76usize, 2usize, 166usize, 27usize, 75usize, 2usize, 114usize, 110usize, 3usize, 0usize];
const FN_311_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 76usize, 113usize, 3usize];
const FN_312_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 76usize, 13usize, 2usize, 27usize, 75usize, 2usize, 114usize, 110usize, 3usize, 0usize];
const FN_313_CALLEES: &[usize] = &[0usize, 166usize, 66usize, 116usize];
const FN_314_CALLEES: &[usize] = &[0usize, 166usize, 166usize, 66usize, 116usize];
const FN_315_GLOBALS: &[usize] = &[33usize];
const FN_315_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 169usize];
const FN_316_CALLEES: &[usize] = &[0usize, 75usize, 166usize, 9usize, 76usize, 113usize, 127usize, 164usize, 108usize, 118usize];
const FN_317_CALLEES: &[usize] = &[0usize, 5usize, 143usize];
const FN_318_CALLEES: &[usize] = &[0usize, 166usize, 104usize, 68usize, 7usize, 5usize, 169usize, 121usize];
const FN_319_CALLEES: &[usize] = &[0usize, 7usize, 143usize];
const FN_320_CALLEES: &[usize] = &[0usize, 129usize, 123usize, 166usize, 68usize, 5usize];
fn bound_adapter_321(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_321(vm, p0, p1, p2, host)
}

const FN_322_CALLEES: &[usize] = &[0usize, 147usize, 166usize, 0usize];
const FN_323_CALLEES: &[usize] = &[0usize, 166usize, 75usize, 0usize];
const FN_324_CALLEES: &[usize] = &[0usize, 113usize, 128usize, 164usize, 166usize, 0usize, 173usize, 75usize, 1usize, 0usize];
const FN_325_GLOBALS: &[usize] = &[34usize];
const FN_325_CALLEES: &[usize] = &[0usize, 76usize, 12usize, 166usize, 10usize, 145usize, 0usize, 113usize, 0usize, 135usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 166usize];
const FN_327_GLOBALS: &[usize] = &[36usize, 35usize];
const FN_327_CALLEES: &[usize] = &[0usize, 166usize, 12usize, 10usize, 153usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 2usize, 170usize, 173usize, 112usize, 76usize, 127usize, 164usize, 125usize, 13usize, 128usize, 63usize, 139usize, 111usize, 8usize];
const FN_329_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 75usize, 2usize, 169usize];
const FN_330_CALLEES: &[usize] = &[0usize, 128usize, 166usize, 166usize, 8usize];
const FN_331_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 75usize, 173usize, 169usize, 136usize, 0usize, 3usize, 116usize];
const FN_332_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 75usize, 173usize, 169usize, 68usize, 78usize, 176usize, 116usize, 10usize, 66usize, 170usize, 74usize];
const FN_333_CALLEES: &[usize] = &[0usize, 166usize, 13usize, 2usize, 4usize, 169usize, 136usize, 0usize, 173usize, 170usize, 116usize, 76usize];
const FN_334_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 11usize, 4usize, 169usize, 136usize, 0usize, 173usize, 116usize, 76usize, 170usize, 14usize];
const FN_335_CALLEES: &[usize] = &[0usize, 166usize, 136usize, 0usize, 173usize, 116usize, 76usize];
const FN_336_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 76usize, 113usize, 127usize, 164usize, 118usize, 114usize];
const FN_337_CALLEES: &[usize] = &[0usize, 166usize, 75usize, 0usize, 76usize, 113usize, 127usize, 164usize, 118usize, 114usize];
const FN_338_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 124usize, 76usize, 113usize, 128usize, 164usize, 135usize, 8usize, 138usize, 136usize, 0usize, 63usize];
const FN_339_CALLEES: &[usize] = &[0usize, 166usize, 12usize];
const FN_340_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 170usize, 116usize, 0usize, 173usize, 76usize, 13usize, 2usize, 13usize, 2usize, 11usize, 4usize, 169usize, 11usize, 146usize, 26usize, 11usize];
const FN_341_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 76usize, 153usize, 2usize, 169usize];
const FN_342_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 9usize, 124usize, 76usize, 113usize, 127usize, 164usize, 0usize, 153usize, 2usize, 169usize];
const FN_343_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 130usize, 113usize, 110usize, 75usize, 0usize, 76usize, 127usize, 164usize, 0usize, 173usize, 124usize, 153usize, 2usize, 169usize];
const FN_344_CALLEES: &[usize] = &[0usize, 76usize, 114usize, 166usize, 128usize, 166usize, 0usize, 63usize, 139usize, 125usize, 123usize, 124usize, 110usize, 13usize, 164usize, 14usize];
const FN_345_GLOBALS: &[usize] = &[23usize];
const FN_345_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize, 58usize, 63usize, 0usize];
const FN_346_CALLEES: &[usize] = &[0usize, 0usize, 166usize, 0usize];
fn bound_adapter_347(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_347(vm, p0, p1, p2, p3, p4, host)
}

const FN_348_GLOBALS: &[usize] = &[23usize, 27usize, 31usize];
const FN_348_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 53usize, 58usize, 52usize, 76usize, 113usize, 10usize, 13usize];
fn bound_adapter_349(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_349(vm, p0, p1, p2, p3, p4, host)
}

const FN_350_CALLEES: &[usize] = &[0usize, 75usize, 166usize, 9usize, 76usize, 113usize, 127usize, 164usize, 118usize, 148usize];
const FN_351_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 166usize, 68usize, 78usize, 176usize, 116usize, 66usize, 127usize, 0usize];
const FN_352_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 166usize, 173usize, 2usize, 169usize];
const FN_353_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize];
const FN_354_CALLEES: &[usize] = &[0usize, 76usize, 114usize, 166usize, 110usize, 9usize, 124usize, 113usize, 15usize, 164usize];
const FN_355_GLOBALS: &[usize] = &[23usize];
const FN_355_CALLEES: &[usize] = &[0usize, 111usize, 166usize, 13usize, 0usize, 63usize, 2usize, 112usize, 76usize, 114usize, 8usize, 164usize, 13usize, 4usize, 169usize];
const FN_356_GLOBALS: &[usize] = &[23usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 63usize, 2usize, 58usize, 169usize];
const FN_357_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_358_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize];
const FN_359_CALLEES: &[usize] = &[0usize, 114usize, 166usize, 116usize, 133usize, 144usize, 166usize, 110usize, 15usize, 0usize];
fn bound_adapter_360(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_360(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_361_CALLEES: &[usize] = &[0usize, 1usize, 164usize];
const FN_362_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 112usize];
const FN_363_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 13usize, 4usize, 2usize, 169usize, 1usize];
const FN_364_CALLEES: &[usize] = &[0usize, 129usize, 164usize, 166usize, 166usize, 128usize, 66usize, 116usize, 129usize, 8usize, 138usize, 139usize, 137usize, 0usize, 173usize, 12usize];
const FN_365_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 11usize];
const FN_366_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 115usize, 4usize, 173usize, 169usize];
const FN_367_CALLEES: &[usize] = &[0usize, 150usize, 166usize, 17usize, 18usize, 151usize, 19usize];
const FN_368_GLOBALS: &[usize] = &[23usize];
const FN_368_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 28usize, 2usize, 63usize, 55usize, 29usize, 169usize, 9usize, 76usize, 113usize, 75usize, 0usize, 127usize, 164usize, 166usize, 139usize, 137usize, 0usize, 173usize, 4usize, 128usize, 27usize, 112usize];
const FN_369_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 166usize, 2usize, 169usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 117usize, 115usize, 111usize, 2usize, 116usize, 27usize, 152usize, 20usize, 4usize, 169usize];
const FN_371_CALLEES: &[usize] = &[0usize, 153usize, 5usize, 4usize, 26usize, 166usize, 0usize, 4usize, 0usize, 28usize, 30usize, 2usize, 13usize, 29usize, 2usize, 169usize, 138usize];
const FN_372_CALLEES: &[usize] = &[0usize, 154usize, 28usize, 13usize, 29usize, 166usize, 26usize, 14usize, 30usize, 2usize, 0usize, 169usize, 2usize, 111usize, 138usize];
const FN_373_CALLEES: &[usize] = &[0usize, 0usize, 139usize, 13usize, 140usize, 141usize, 3usize, 166usize, 2usize, 169usize, 153usize, 28usize, 29usize, 26usize, 2usize, 4usize];
const FN_374_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 155usize, 13usize, 2usize, 4usize, 17usize, 5usize, 6usize, 7usize, 169usize];
const FN_375_CALLEES: &[usize] = &[0usize, 155usize, 142usize, 166usize, 13usize, 31usize, 75usize, 0usize, 76usize, 113usize, 128usize, 164usize, 166usize, 0usize, 173usize, 10usize, 136usize, 63usize, 132usize, 6usize, 4usize, 4usize, 27usize, 114usize, 4usize, 2usize, 169usize, 1usize, 156usize, 111usize, 140usize];
const FN_376_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 164usize, 10usize, 166usize, 2usize, 169usize];
const FN_377_CALLEES: &[usize] = &[0usize, 116usize, 166usize, 75usize, 143usize, 155usize, 10usize, 164usize, 166usize, 136usize, 0usize, 63usize, 113usize, 128usize, 131usize, 6usize, 4usize, 13usize, 7usize, 5usize, 109usize, 169usize, 2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 26usize, 4usize, 27usize, 4usize, 169usize, 1usize, 28usize, 14usize, 118usize, 115usize, 144usize, 29usize, 2usize, 0usize, 153usize];
const FN_379_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 116usize, 26usize, 166usize, 145usize, 29usize, 2usize, 0usize, 4usize, 169usize];
const FN_380_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 26usize, 166usize, 29usize, 2usize, 0usize, 4usize, 169usize];
const FN_381_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 111usize, 116usize, 2usize, 169usize, 166usize];
const FN_382_CALLEES: &[usize] = &[0usize, 153usize, 13usize, 28usize, 2usize, 166usize, 14usize, 0usize, 4usize, 26usize, 29usize, 169usize, 2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 114usize];
const FN_384_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 173usize, 0usize, 11usize, 16usize, 155usize, 118usize, 27usize, 112usize, 2usize, 4usize, 169usize];
const FN_385_CALLEES: &[usize] = &[0usize, 156usize, 13usize, 116usize, 157usize, 4usize, 169usize];
const FN_386_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 7usize, 4usize, 169usize];
const FN_387_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 13usize, 3usize, 7usize, 76usize, 11usize, 3usize, 169usize, 2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 7usize, 3usize, 26usize, 166usize, 5usize, 169usize];
const FN_389_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 76usize];
const FN_390_GLOBALS: &[usize] = &[23usize];
const FN_390_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 63usize, 2usize, 0usize, 102usize, 17usize, 2usize, 58usize, 101usize, 169usize];
const FN_391_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 0usize, 63usize, 2usize, 0usize, 17usize, 153usize, 2usize, 3usize, 4usize, 169usize];
const FN_392_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 63usize, 0usize, 18usize, 3usize, 8usize, 4usize];
const FN_393_CALLEES: &[usize] = &[0usize, 13usize, 115usize, 166usize, 104usize, 130usize, 26usize, 2usize, 169usize, 7usize, 27usize, 153usize];
const FN_394_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 63usize, 2usize, 3usize, 114usize, 7usize, 5usize, 109usize, 169usize, 13usize, 2usize, 71usize, 4usize, 11usize, 73usize];
const FN_395_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 158usize, 19usize, 5usize, 114usize, 110usize, 7usize, 6usize];
const FN_396_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 165usize, 164usize, 13usize, 1usize, 169usize];
const FN_397_CALLEES: &[usize] = &[0usize, 166usize, 9usize, 75usize, 0usize, 76usize, 113usize, 127usize, 164usize, 16usize];
const FN_398_CALLEES: &[usize] = &[0usize, 118usize];
const FN_399_CALLEES: &[usize] = &[0usize, 114usize];
const FN_400_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 13usize, 2usize, 11usize, 4usize, 169usize];
const FN_401_CALLEES: &[usize] = &[0usize, 13usize, 166usize, 2usize, 165usize, 164usize, 26usize, 11usize, 75usize, 115usize, 104usize, 4usize, 169usize];
const FN_402_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 63usize, 0usize, 4usize, 17usize];
const FN_403_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 17usize];
const FN_404_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 2usize, 0usize];
const FN_405_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 173usize, 18usize, 3usize, 4usize, 2usize, 0usize, 13usize, 11usize, 4usize, 169usize];
const FN_406_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 173usize, 18usize, 3usize, 4usize];
const FN_407_CALLEES: &[usize] = &[0usize, 136usize, 166usize, 0usize, 63usize, 16usize, 137usize, 164usize, 4usize, 6usize, 5usize];
const FN_408_CALLEES: &[usize] = &[0usize, 166usize, 164usize, 63usize, 159usize, 133usize, 170usize, 116usize, 149usize, 16usize, 137usize, 5usize, 7usize, 4usize];
const FN_409_CALLEES: &[usize] = &[0usize, 122usize, 166usize, 0usize, 13usize, 75usize, 130usize, 116usize, 117usize, 0usize, 76usize, 113usize, 128usize, 164usize, 166usize, 0usize, 63usize, 0usize, 147usize, 2usize, 169usize, 148usize, 160usize, 146usize];
const FN_410_CALLEES: &[usize] = &[0usize, 166usize, 122usize, 13usize, 14usize, 2usize, 0usize, 27usize, 153usize, 76usize, 169usize, 0usize, 147usize, 148usize, 160usize, 146usize, 164usize, 114usize, 4usize, 26usize];
const FN_411_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 13usize, 76usize, 27usize, 153usize, 2usize, 75usize, 26usize, 113usize, 128usize, 164usize, 166usize, 0usize, 173usize, 169usize];
const FN_412_CALLEES: &[usize] = &[0usize, 166usize, 133usize, 164usize, 10usize];
const FN_413_CALLEES: &[usize] = &[0usize, 76usize, 166usize, 13usize, 11usize, 0usize, 113usize, 127usize, 164usize, 134usize, 9usize, 0usize, 173usize, 13usize];
const FN_414_CALLEES: &[usize] = &[0usize, 166usize, 1usize, 9usize, 149usize];
const FN_415_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 166usize, 13usize, 1usize, 169usize];
const FN_416_CALLEES: &[usize] = &[0usize, 166usize, 75usize, 1usize];
const FN_417_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 159usize, 9usize, 170usize, 116usize, 8usize, 0usize, 173usize, 131usize, 123usize];
const FN_418_CALLEES: &[usize] = &[0usize, 166usize, 21usize, 159usize, 9usize, 170usize, 116usize, 8usize];
const FN_419_CALLEES: &[usize] = &[0usize, 117usize, 68usize, 13usize, 166usize, 2usize, 115usize, 4usize, 72usize, 169usize];
const FN_420_GLOBALS: &[usize] = &[29usize];
const FN_420_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 166usize, 0usize, 162usize, 170usize, 116usize, 0usize, 24usize, 63usize, 0usize, 4usize, 76usize, 13usize, 2usize, 150usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 13usize, 21usize, 11usize, 169usize];
const FN_421_GLOBALS: &[usize] = &[29usize];
const FN_421_CALLEES: &[usize] = &[0usize, 166usize, 114usize, 10usize, 21usize, 159usize, 9usize, 8usize, 0usize, 161usize];
const FN_422_GLOBALS: &[usize] = &[23usize];
const FN_422_CALLEES: &[usize] = &[0usize, 63usize];
const FN_423_CALLEES: &[usize] = &[0usize, 166usize];
const FN_424_GLOBALS: &[usize] = &[29usize, 23usize];
const FN_424_CALLEES: &[usize] = &[0usize, 173usize, 166usize, 76usize, 13usize, 58usize, 2usize];
const FN_425_CALLEES: &[usize] = &[0usize, 166usize, 116usize, 0usize, 0usize, 63usize, 170usize];
const FN_426_CALLEES: &[usize] = &[0usize, 166usize, 24usize, 170usize, 116usize];
const FN_427_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 169usize];
const FN_428_CALLEES: &[usize] = &[0usize, 12usize, 166usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 2usize, 169usize, 11usize];
const FN_429_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 63usize, 12usize, 170usize, 116usize, 1usize, 13usize, 4usize, 2usize, 169usize];
const FN_430_CALLEES: &[usize] = &[0usize, 133usize, 164usize, 166usize, 1usize, 11usize, 4usize, 6usize];
const FN_431_CALLEES: &[usize] = &[0usize, 166usize, 24usize];
fn bound_adapter_432(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_432(vm, p0, p1, p2, p3, p4, host)
}

const FN_433_CALLEES: &[usize] = &[0usize, 166usize, 0usize, 63usize, 116usize, 170usize];
const FN_434_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 116usize, 0usize, 24usize, 170usize, 1usize, 13usize, 2usize, 13usize, 4usize, 2usize, 169usize];
const FN_435_GLOBALS: &[usize] = &[23usize];
const FN_435_CALLEES: &[usize] = &[0usize, 2usize, 166usize, 0usize, 63usize, 21usize, 58usize, 12usize, 152usize, 170usize, 116usize];
fn bound_adapter_436(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_436(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_437_CALLEES: &[usize] = &[0usize, 26usize, 166usize, 112usize];
const FN_438_GLOBALS: &[usize] = &[25usize, 29usize];
const FN_438_CALLEES: &[usize] = &[0usize, 1usize, 126usize, 166usize, 134usize, 0usize, 173usize, 131usize, 123usize, 133usize, 144usize, 164usize, 122usize, 114usize, 146usize, 170usize, 119usize, 22usize, 10usize, 21usize, 159usize, 9usize, 8usize, 10usize, 23usize];
const FN_439_CALLEES: &[usize] = &[0usize, 96usize, 163usize, 94usize];
const FN_440_CALLEES: &[usize] = &[0usize, 97usize, 164usize, 98usize, 166usize];
const FN_441_CALLEES: &[usize] = &[166usize];
const FN_462_CALLEES: &[usize] = &[159usize];
const FN_464_CALLEES: &[usize] = &[166usize];
const FN_467_CALLEES: &[usize] = &[166usize];
const FN_471_CALLEES: &[usize] = &[166usize];
const FN_472_CALLEES: &[usize] = &[166usize];
const FN_478_CALLEES: &[usize] = &[166usize];
const FN_481_CALLEES: &[usize] = &[166usize];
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
const FN_511_CALLEES: &[usize] = &[166usize];
const FN_512_CALLEES: &[usize] = &[166usize];
const FN_513_CALLEES: &[usize] = &[166usize];
const FN_514_CALLEES: &[usize] = &[0usize, 166usize, 165usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dfecf3fe66af, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cbb59fb20a1a, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_db4c6f8bf6e7, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_347, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_888748818ce1, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_a9d0464685d5, globals: &[], callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fb78714f20d, globals: &[], callees: FN_408_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_30f0ddf8ccef, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_186d1c0e26c0, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50e9ba939fbe, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0376aa1c1c74, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c59267b7a6aa, globals: &[], callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_9bf83e8c7b7c, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e1fea392230b, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_3683a2f8d7e9, globals: &[], callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5f0084b4ceaf, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_17de53d44a90, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ead8d71a7055, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c6220dba7040, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_360, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_8e66c501da8e, globals: &[], callees: FN_430_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7c29cabc1d68, globals: &[], callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ba96dccaf47, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_be76f48db77a, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_ea9558319316, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_b4a27025f49f, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_3649452f5136, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_51dd3c1c9f55, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_3649452f5136, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_0cdf8809564c, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: bound_adapter_321, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e8fc0c2f6c4c, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e9e8becfb495, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_20ed2f71bb81, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b1c0fec53e81, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_58bfa0877828, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c0296a3eb653, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c3c63bc3aa84, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_158805595e37, globals: &[], callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_73262c1265b2, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4888a81e5103, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a94e150f0ed3, globals: &[], callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2517c01a4683, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e7a41cbf4b02, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fde424840c21, globals: &[], callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7186993646f4, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_1055035dd8c0, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_902d24f0bc42, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_349, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_432, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_075c1277a47f, globals: &[], callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fb385db0669e, globals: &[], callees: FN_434_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c8ef7b3bf66b, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: bound_adapter_436, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e7be8c810ebd, globals: &[], callees: FN_428_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a6c61910f471, globals: &[], callees: FN_429_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_1cfdac67b063, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a9d07fdbedd6, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_17e4d117a9e2, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: crate::ChunkFns::f_ef4eaf847aa4, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fbaa521b0850, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f008f64e784a, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_9b9e4d79c2a8, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_59a0410eeb26, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dcce91d2e133, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_027e6ffc1a1a, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_027e6ffc1a1a, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f9611536c652, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_0f8beff50967, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_d86c679958c9, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_7a16f73439fd, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c83374c783a1, globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_96e619be102f, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8af17106adda, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3fb365f8d3d7, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5115d7f51194, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_693942cdcc00, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b732433177f0, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6fd970fde795, globals: FN_325_GLOBALS, callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4b73f85df29c, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_426d859a938f, globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2d42b20c8b6d, globals: &[], callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ce6c067746b7, globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_79fac7176254, globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_467c28fe0b64, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_89fc6bb3da58, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_8fe24f841c8a, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0a29a9c37dbd, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a5de646d9370, globals: &[], callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_92e33a06770e, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_fd7bec7f0343, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c144f3e8be87, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6b052b116544, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_5608bc66d021, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f9c88727993d, globals: &[], callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_7eccae14747f, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f96711f5d0ad, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_24ebf50f1ba1, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_00ffc2a16896, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_567c2527c953, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_7e9084dc9fc6, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_580a7922b5b6, globals: &[], callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2966cc564236, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c4f4901b79c3, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_2502a8af3ff6, globals: &[], callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d48b2a414280, globals: &[], callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c6e97ee70046, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5015758bb709, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3948a84700b8, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_162b60a1a7e7, globals: &[], callees: FN_462_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_11c79f5620b0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ea4faf22326d, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a43a5ae7b21f, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_140fb33a5afe, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_32917fc773d9, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_fa57b0c2b6ab, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_2c680f88091b, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_7d1f4d7fcad4, globals: &[], callees: &[] },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c55926dd782d, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_467_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_481_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e79c4e116bfd, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_bc6c808270d1, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8fa562cbc853, globals: &[], callees: FN_493_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c3c4818e5a41, globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_86a5c067518d, globals: &[], callees: FN_374_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61521f04344c, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b953838600c1, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_6cb216adc685, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_c7ad525e5a02, globals: &[], callees: FN_362_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a46dcb1ea662, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f2a85c4ee930, globals: &[], callees: FN_357_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ea2a791c1e09, globals: &[], callees: FN_358_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b6cf541461dc, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a4773ed743de, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6330d70d2baa, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fdf7a8c602a3, globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_fdb2a8a65c1a, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c47768631c90, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_accfcbd09a78, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bd21a306594f, globals: &[], callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a322913b6a8f, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9607d677c9db, globals: &[], callees: FN_490_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_494_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_31af32cb558c, globals: &[], callees: FN_207_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3b6f3fbbb4a3, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f0da2366c908, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7503dfb81265, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deaf01e451f9, globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ea9ae49cf4e8, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a73ab5eebd75, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b96282108807, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_419c292e1d24, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a996482bc1ef, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_806bebbe070b, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c1b45e6caaf4, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_bc690076b9b5, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6fcbee9f82a3, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_583fc004ab13, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d4b9e9163611, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_5ec036ffae9b, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1cb4444243c5, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_23f5b44f7af2, globals: &[], callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_8cd652216c79, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fff6398d8994, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_dc6e5bdb37fc, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5f02441fff39, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_7006172bb45c, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_472_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_b72dd4508945, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_513_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bae3ae8abdb, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_241fa345f31b, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_162c1688385e, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a3eb421629c7, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_853e96823915, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_90383cde56ba, globals: &[], callees: FN_512_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_453b12f8e241, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f6caa6e6fc2a, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6da45e6623e3, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_4ca954bae270, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a1df693f599, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_428301bbe702, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_16b21026a7f2, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0e5bb44a1e78, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ffdee7c93cbe, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3eb654e927a1, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3927290801c7, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d89853f7c7c5, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_49de3a4260ff, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5e048dbe7c1f, globals: &[], callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f26f1b9b1ce2, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a4b8b05c5fad, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_45817b7043dc, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fdb0906f56bb, globals: &[], callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: crate::ChunkFns::f_a16a8a18d3fb, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_990600c4a836, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_34a49f345dca, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_cd8a1d759898, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_db0ffa8054bf, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4ace6e6fdc3c, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e95ccc3f0b3d, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_96af5b585aea, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e4afd653eea2, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_5e4fbe80a2d9, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_35040c6ad2ee, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_038735e9e9c7, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50743e251c31, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a4564f09a357, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_975343290a87, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2e9ae6967fad, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_fec92329e980, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_87a4332dcdea, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_d725ff05410f, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_3505cdd4951f, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_49eed9e9e18f, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_97d4a47a22ec, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_9b4a1c598462, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a2a7ff38a2b7, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_50dcb07f1190, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e06c1569c94c, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_158afcdc83e9, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e59a8e4dd5a8, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_3115182d87f1, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_04292::ChunkFns::f_bf98b8c73ee9, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_f8c1fa65c96f, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_46d8beeec159, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_9c0d878b1a6c, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_ef0263fa8fe1, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e35c1d781ec7, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e763c10843ac, globals: &[], callees: FN_265_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_6434cc0b492a, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_df10f54c504f, globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e01c94fc6cab, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_aed09ff7e27e, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_905321142c9b, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1a7948f6337b, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_89d41f426fd7, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_94015b9fbf5a, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b3a95b9a25fa, globals: &[], callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_6774602392dd, globals: &[], callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_30d3ae4a1ba8, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cb298d486027, globals: &[], callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_da0ef5f250a2, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_b50766a42176, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_de80390622fc, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_2463e72cc539, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b56a3042fc4f, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_daea03bcd7bc, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8e63c9bed8d7, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_25c1d52bfbf5, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e3d4e644d6be, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a41907e41763, globals: &[], callees: FN_439_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6f07359304f0, globals: &[], callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_c1c69edd038d, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_7b2b3771f8f7, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_4d009124fde0, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c239f066ccbc, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_79815729aec3, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_16e5e69025c5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_53b864d8a1de, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f0d844e740e3, globals: &[], callees: FN_380_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_470053343055, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ce7a44b7f744, globals: &[], callees: FN_507_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4ce1c3955399, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee190614c423, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_15ed6333638e, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a95199099e27, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_609444ff4048, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f36d2b83b7ff, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_464_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_478_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6e1bc397641, globals: &[], callees: FN_511_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_83f2cd4c9f77, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_92792_3::ChunkFns::f_ce4a4f4eaaf0, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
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
    (1116720u128, [0x97, 0xed, 0x01, 0x2f, 0x0e, 0x86, 0x8d, 0xfa, 0x7e, 0xf0, 0x10, 0x0e, 0x38, 0x1c, 0x8d, 0xbe, 0x28, 0xb8, 0x47, 0x88, 0x51, 0xd2, 0xe7, 0x3f, 0x96, 0xc2, 0xee, 0xa3, 0xa4, 0x39, 0x2f, 0x7c]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590017410",
    accounting_version: 2u32,
    wasm_sha256: [0xa6, 0xc7, 0x1e, 0xbe, 0x4b, 0x08, 0x64, 0x0d, 0xa0, 0x71, 0x94, 0xcf, 0x91, 0x6f, 0xd1, 0xc9, 0x7b, 0x52, 0xc6, 0x27, 0x95, 0x59, 0xaf, 0x62, 0xc0, 0xfe, 0x05, 0x5a, 0xf8, 0xf7, 0x67, 0x86],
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
    Func321(i32, i32, i32),
    Func349(i32, i32, i64, i32, i32),
    Func436(i32, i32, i64, i64, i32, i32),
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
                    TailTarget_i32::Func321(p0, p1, p2) => step_val = SubstituteInstance::fn_321_step(vm, p0, p1, p2, host)?,
                    TailTarget_i32::Func349(p0, p1, p2, p3, p4) => step_val = SubstituteInstance::fn_349_step(vm, p0, p1, p2, p3, p4, host)?,
                    TailTarget_i32::Func436(p0, p1, p2, p3, p4, p5) => step_val = SubstituteInstance::fn_436_step(vm, p0, p1, p2, p3, p4, p5, host)?,
                },
            }
        }
    }

}

impl SubstituteInstance {
    #[inline(never)]
    fn fn_321_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 111usize, s_i32_0, host);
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
    s_i32_0 = vm.get_i32(23usize)?;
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                            s_i32_1 = vm.get_i32(23usize)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l25;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 112usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                                    s_i32_0 = vm.get_i32(23usize)?;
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
            s_i32_1 = vm.get_i32(23usize)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_52: {
                if s_i32_0 != 0 {
                    s_i32_0 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 112usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                            s_i32_0 = vm.get_i32(23usize)?;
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

    fn fn_321(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_321_step(vm, p0, p1, p2, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    fn fn_347(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 76usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 54usize, s_i32_0, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_2 = __t13;
    let __t14 = s_i32_0;
    let __t15 = s_i32_1;
    let __t16 = s_i32_2;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func321(__t14, __t15, __t16)), host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
            s_i32_1 = vm.get_i32(23usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 53usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 76usize, s_i32_2, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 58usize, s_i32_0, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            l39 = s_i32_0;
            s_i32_0 = l39;
            s_i32_1 = vm.get_i32(23usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = l39;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 52usize, s_i32_0, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 76usize, s_i32_2, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 76usize, s_i32_0, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l46 = s_i32_0;
            s_i32_0 = l46;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 113usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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

    #[inline(never)]
    fn fn_360(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 144usize, s_i32_0, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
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
    fn fn_432(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func436(__t42, __t43, __t44, __t45, __t46, __t47)), host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 104usize, s_i32_0, s_i32_1, host);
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
    fn fn_436_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 63usize, s_i32_0, host);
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

    fn fn_436(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_436_step(vm, p0, p1, p2, p3, p4, p5, host)?;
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

pub mod desc_1 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 24usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_CALLEES: &[usize] = &[0usize, 34usize, 10usize];
const FN_7_GLOBALS: &[usize] = &[14usize];
const FN_7_CALLEES: &[usize] = &[0usize, 116usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize];
const FN_9_CALLEES: &[usize] = &[0usize, 10usize];
const FN_10_CALLEES: &[usize] = &[0usize, 117usize];
const FN_11_CALLEES: &[usize] = &[0usize, 117usize];
const FN_12_CALLEES: &[usize] = &[0usize, 25usize];
const FN_13_CALLEES: &[usize] = &[0usize, 116usize];
const FN_14_CALLEES: &[usize] = &[0usize, 102usize];
const FN_15_CALLEES: &[usize] = &[0usize, 102usize];
const FN_16_CALLEES: &[usize] = &[0usize, 102usize];
const FN_17_CALLEES: &[usize] = &[0usize, 13usize];
const FN_18_CALLEES: &[usize] = &[0usize, 13usize];
const FN_19_CALLEES: &[usize] = &[0usize, 13usize];
const FN_20_CALLEES: &[usize] = &[0usize];
const FN_21_CALLEES: &[usize] = &[0usize, 26usize];
const FN_22_CALLEES: &[usize] = &[0usize, 27usize];
const FN_23_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_24_CALLEES: &[usize] = &[0usize, 116usize];
const FN_25_CALLEES: &[usize] = &[0usize, 117usize];
const FN_26_CALLEES: &[usize] = &[0usize, 26usize];
const FN_27_CALLEES: &[usize] = &[0usize, 32usize, 118usize, 33usize, 2usize];
const FN_28_CALLEES: &[usize] = &[0usize, 33usize, 118usize, 32usize, 2usize];
const FN_29_CALLEES: &[usize] = &[0usize, 28usize];
const FN_30_CALLEES: &[usize] = &[0usize, 29usize];
const FN_31_CALLEES: &[usize] = &[0usize, 30usize];
const FN_32_CALLEES: &[usize] = &[0usize, 26usize];
const FN_33_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_33_CALLEES: &[usize] = &[0usize, 34usize, 10usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_35_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_36_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_36_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_37_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_38_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_38_CALLEES: &[usize] = &[0usize, 6usize, 35usize, 102usize];
const FN_39_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_39_CALLEES: &[usize] = &[0usize, 102usize, 32usize];
const FN_40_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_40_CALLEES: &[usize] = &[0usize, 102usize, 33usize];
const FN_41_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_41_CALLEES: &[usize] = &[0usize, 10usize, 36usize, 102usize];
const FN_42_GLOBALS: &[usize] = &[9usize];
const FN_42_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_43_GLOBALS: &[usize] = &[9usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_44_GLOBALS: &[usize] = &[9usize];
const FN_44_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_45_GLOBALS: &[usize] = &[9usize];
const FN_45_CALLEES: &[usize] = &[0usize, 102usize];
const FN_46_GLOBALS: &[usize] = &[9usize];
const FN_46_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_47_GLOBALS: &[usize] = &[14usize, 1usize];
const FN_47_CALLEES: &[usize] = &[0usize, 116usize, 102usize, 13usize, 103usize, 0usize, 32usize, 2usize, 10usize, 36usize, 37usize, 119usize];
const FN_48_CALLEES: &[usize] = &[0usize];
const FN_49_CALLEES: &[usize] = &[0usize, 102usize];
const FN_50_CALLEES: &[usize] = &[0usize, 1usize, 118usize, 0usize, 102usize];
const FN_51_CALLEES: &[usize] = &[0usize, 0usize, 118usize, 1usize, 102usize];
const FN_52_CALLEES: &[usize] = &[0usize, 102usize];
const FN_53_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_54_CALLEES: &[usize] = &[0usize, 102usize];
const FN_55_CALLEES: &[usize] = &[0usize, 0usize, 118usize];
const FN_56_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 118usize];
const FN_57_CALLEES: &[usize] = &[0usize, 18usize];
const FN_58_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_59_GLOBALS: &[usize] = &[15usize];
const FN_59_CALLEES: &[usize] = &[0usize, 16usize, 2usize, 11usize];
const FN_60_CALLEES: &[usize] = &[0usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize];
const FN_62_CALLEES: &[usize] = &[0usize];
const FN_63_CALLEES: &[usize] = &[0usize, 102usize];
const FN_64_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 17usize, 2usize, 11usize];
const FN_66_CALLEES: &[usize] = &[0usize, 1usize];
const FN_67_CALLEES: &[usize] = &[0usize, 102usize];
const FN_68_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 120usize, 102usize, 13usize, 121usize, 122usize, 123usize, 1usize, 0usize, 104usize];
const FN_69_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 120usize, 1usize, 124usize, 123usize, 125usize, 0usize, 32usize, 2usize, 126usize, 117usize, 13usize, 15usize, 1usize];
const FN_70_GLOBALS: &[usize] = &[14usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 10usize, 102usize, 32usize, 0usize, 2usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 12usize, 14usize, 0usize, 0usize, 104usize];
const FN_72_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 104usize];
const FN_73_CALLEES: &[usize] = &[0usize, 19usize];
const FN_74_CALLEES: &[usize] = &[0usize, 20usize, 1usize, 118usize, 117usize, 1usize];
const FN_75_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 27usize, 19usize, 1usize];
const FN_76_CALLEES: &[usize] = &[0usize, 27usize, 19usize, 102usize, 1usize, 5usize, 23usize, 9usize, 104usize, 118usize, 105usize, 127usize, 125usize, 14usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 27usize, 19usize, 13usize, 104usize, 13usize];
const FN_78_CALLEES: &[usize] = &[0usize, 27usize, 19usize, 102usize, 9usize, 1usize, 104usize, 12usize, 14usize];
const FN_79_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 27usize, 19usize, 16usize, 14usize, 9usize, 104usize, 118usize, 105usize, 14usize];
const FN_80_CALLEES: &[usize] = &[0usize, 27usize, 26usize, 1usize];
const FN_81_CALLEES: &[usize] = &[0usize, 27usize, 19usize, 1usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize, 18usize, 102usize];
const FN_83_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 18usize, 13usize, 2usize, 15usize, 26usize, 125usize, 117usize, 127usize, 2usize, 104usize];
const FN_84_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 18usize, 13usize, 19usize, 104usize];
const FN_86_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 18usize, 13usize, 26usize, 21usize, 19usize, 16usize, 104usize];
const FN_87_CALLEES: &[usize] = &[0usize, 27usize, 18usize, 102usize];
const FN_88_GLOBALS: &[usize] = &[14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 116usize, 18usize, 13usize, 102usize, 13usize, 13usize, 14usize, 11usize, 117usize, 16usize, 33usize, 2usize, 28usize, 104usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_90_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 128usize, 129usize, 9usize, 26usize, 17usize, 0usize, 104usize];
const FN_91_CALLEES: &[usize] = &[0usize, 12usize, 14usize, 126usize, 0usize, 118usize, 117usize, 20usize, 1usize, 33usize, 105usize, 127usize];
const FN_92_CALLEES: &[usize] = &[0usize, 26usize, 120usize, 124usize, 123usize, 125usize];
const FN_93_GLOBALS: &[usize] = &[14usize];
const FN_93_CALLEES: &[usize] = &[0usize, 40usize, 43usize, 36usize];
const FN_94_CALLEES: &[usize] = &[0usize, 62usize];
const FN_95_CALLEES: &[usize] = &[0usize, 102usize];
const FN_96_CALLEES: &[usize] = &[0usize, 102usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 102usize];
const FN_99_CALLEES: &[usize] = &[0usize, 70usize];
const FN_100_GLOBALS: &[usize] = &[20usize, 17usize, 18usize];
const FN_100_CALLEES: &[usize] = &[0usize, 130usize];
const FN_101_GLOBALS: &[usize] = &[20usize];
const FN_101_CALLEES: &[usize] = &[0usize, 130usize, 31usize, 6usize, 35usize, 40usize, 1usize, 12usize];
const FN_102_GLOBALS: &[usize] = &[17usize];
const FN_102_CALLEES: &[usize] = &[0usize, 130usize];
const FN_103_CALLEES: &[usize] = &[0usize, 72usize];
const FN_104_CALLEES: &[usize] = &[0usize, 43usize, 1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 43usize, 2usize];
const FN_106_CALLEES: &[usize] = &[0usize, 63usize];
const FN_107_CALLEES: &[usize] = &[0usize, 130usize];
const FN_108_CALLEES: &[usize] = &[0usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 3usize];
const FN_110_CALLEES: &[usize] = &[0usize, 102usize];
const FN_111_CALLEES: &[usize] = &[0usize, 102usize];
const FN_112_CALLEES: &[usize] = &[0usize, 102usize];
const FN_113_CALLEES: &[usize] = &[0usize, 102usize];
const FN_114_CALLEES: &[usize] = &[0usize, 53usize];
const FN_115_CALLEES: &[usize] = &[0usize, 53usize];
const FN_116_CALLEES: &[usize] = &[0usize, 102usize];
const FN_117_CALLEES: &[usize] = &[0usize];
const FN_118_CALLEES: &[usize] = &[0usize, 53usize];
const FN_119_CALLEES: &[usize] = &[0usize];
const FN_120_CALLEES: &[usize] = &[0usize, 64usize];
const FN_121_CALLEES: &[usize] = &[0usize, 65usize];
const FN_122_CALLEES: &[usize] = &[0usize, 130usize];
const FN_123_CALLEES: &[usize] = &[0usize, 45usize];
const FN_124_CALLEES: &[usize] = &[0usize, 43usize, 5usize];
const FN_125_CALLEES: &[usize] = &[0usize, 45usize, 69usize];
const FN_126_CALLEES: &[usize] = &[0usize, 66usize];
const FN_127_CALLEES: &[usize] = &[0usize, 67usize];
const FN_128_CALLEES: &[usize] = &[0usize, 68usize];
const FN_129_CALLEES: &[usize] = &[0usize, 1usize];
const FN_130_CALLEES: &[usize] = &[0usize, 69usize];
const FN_131_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_131_CALLEES: &[usize] = &[0usize, 44usize, 70usize, 102usize];
const FN_132_GLOBALS: &[usize] = &[20usize, 1usize, 17usize, 18usize, 9usize];
const FN_132_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 31usize, 31usize, 39usize, 40usize, 52usize];
const FN_133_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_133_CALLEES: &[usize] = &[0usize, 39usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 69usize, 40usize, 102usize, 70usize, 72usize];
const FN_135_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_135_CALLEES: &[usize] = &[0usize, 46usize, 71usize, 102usize];
const FN_136_GLOBALS: &[usize] = &[17usize, 20usize, 9usize];
const FN_136_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 52usize];
const FN_137_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_137_CALLEES: &[usize] = &[0usize, 102usize, 43usize, 32usize, 39usize];
const FN_138_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 118usize, 1usize, 2usize];
const FN_139_GLOBALS: &[usize] = &[20usize, 9usize];
const FN_139_CALLEES: &[usize] = &[0usize, 47usize, 72usize, 102usize];
const FN_140_GLOBALS: &[usize] = &[9usize];
const FN_140_CALLEES: &[usize] = &[0usize, 47usize, 102usize, 15usize];
const FN_141_GLOBALS: &[usize] = &[9usize];
const FN_141_CALLEES: &[usize] = &[0usize, 102usize];
const FN_142_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_142_CALLEES: &[usize] = &[0usize, 40usize, 102usize, 43usize];
const FN_143_GLOBALS: &[usize] = &[9usize];
const FN_143_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_144_GLOBALS: &[usize] = &[9usize];
const FN_144_CALLEES: &[usize] = &[0usize, 102usize];
const FN_145_GLOBALS: &[usize] = &[9usize];
const FN_145_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_146_GLOBALS: &[usize] = &[20usize, 1usize, 17usize, 18usize];
const FN_146_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 31usize, 31usize, 39usize, 40usize, 52usize];
const FN_147_CALLEES: &[usize] = &[0usize, 43usize, 34usize, 39usize];
const FN_148_CALLEES: &[usize] = &[0usize, 43usize, 35usize, 39usize];
const FN_149_GLOBALS: &[usize] = &[20usize];
const FN_149_CALLEES: &[usize] = &[0usize, 72usize];
const FN_150_CALLEES: &[usize] = &[0usize, 43usize, 36usize, 39usize];
const FN_151_CALLEES: &[usize] = &[0usize, 102usize];
const FN_152_GLOBALS: &[usize] = &[23usize];
const FN_152_CALLEES: &[usize] = &[0usize, 98usize, 87usize, 97usize, 99usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_CALLEES: &[usize] = &[0usize, 60usize];
const FN_155_CALLEES: &[usize] = &[0usize];
const FN_156_CALLEES: &[usize] = &[0usize];
const FN_157_CALLEES: &[usize] = &[0usize];
const FN_158_CALLEES: &[usize] = &[0usize, 97usize, 106usize];
const FN_159_CALLEES: &[usize] = &[0usize, 94usize];
const FN_160_CALLEES: &[usize] = &[0usize, 131usize];
const FN_161_GLOBALS: &[usize] = &[23usize];
const FN_161_CALLEES: &[usize] = &[0usize, 11usize, 0usize, 102usize];
const FN_162_GLOBALS: &[usize] = &[23usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize];
const FN_163_CALLEES: &[usize] = &[0usize, 55usize];
const FN_164_CALLEES: &[usize] = &[0usize, 11usize, 0usize, 102usize, 87usize];
const FN_165_CALLEES: &[usize] = &[0usize, 31usize, 57usize, 40usize, 87usize];
const FN_166_CALLEES: &[usize] = &[0usize, 5usize, 87usize, 0usize];
const FN_167_CALLEES: &[usize] = &[0usize, 6usize];
const FN_168_CALLEES: &[usize] = &[0usize, 102usize, 87usize];
const FN_169_CALLEES: &[usize] = &[0usize, 78usize];
const FN_170_CALLEES: &[usize] = &[0usize, 78usize];
const FN_171_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 28usize, 1usize, 11usize, 1usize, 0usize, 16usize, 104usize, 87usize];
const FN_172_CALLEES: &[usize] = &[0usize];
const FN_173_CALLEES: &[usize] = &[0usize, 78usize];
const FN_174_CALLEES: &[usize] = &[0usize, 78usize];
const FN_175_GLOBALS: &[usize] = &[23usize];
const FN_175_CALLEES: &[usize] = &[0usize, 69usize, 102usize];
const FN_176_CALLEES: &[usize] = &[0usize, 95usize];
const FN_177_CALLEES: &[usize] = &[0usize, 100usize, 87usize];
const FN_178_CALLEES: &[usize] = &[0usize, 131usize];
const FN_179_GLOBALS: &[usize] = &[23usize];
const FN_179_CALLEES: &[usize] = &[0usize, 60usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 96usize];
const FN_181_CALLEES: &[usize] = &[0usize, 61usize, 73usize];
const FN_182_CALLEES: &[usize] = &[0usize, 96usize];
const FN_183_GLOBALS: &[usize] = &[23usize, 1usize];
const FN_183_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 102usize, 87usize];
const FN_184_CALLEES: &[usize] = &[0usize, 96usize, 53usize, 73usize, 102usize];
const FN_185_GLOBALS: &[usize] = &[20usize, 9usize, 17usize];
const FN_185_CALLEES: &[usize] = &[0usize, 70usize, 102usize, 1usize, 116usize, 44usize, 45usize];
const FN_186_GLOBALS: &[usize] = &[9usize];
const FN_186_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 46usize];
const FN_187_GLOBALS: &[usize] = &[9usize];
const FN_187_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 47usize];
const FN_188_GLOBALS: &[usize] = &[14usize, 9usize];
const FN_188_CALLEES: &[usize] = &[0usize, 102usize, 70usize];
const FN_189_GLOBALS: &[usize] = &[9usize];
const FN_189_CALLEES: &[usize] = &[0usize, 65usize, 102usize, 9usize];
const FN_190_GLOBALS: &[usize] = &[9usize];
const FN_190_CALLEES: &[usize] = &[0usize, 65usize, 102usize, 10usize];
const FN_191_GLOBALS: &[usize] = &[9usize];
const FN_191_CALLEES: &[usize] = &[0usize, 65usize, 102usize, 11usize];
const FN_192_GLOBALS: &[usize] = &[23usize, 1usize];
const FN_192_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 102usize, 87usize];
const FN_193_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_194_GLOBALS: &[usize] = &[14usize];
const FN_194_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 1usize];
const FN_195_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_196_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 11usize, 16usize, 0usize, 104usize];
const FN_197_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 11usize, 16usize, 104usize, 69usize];
const FN_198_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 28usize, 0usize, 11usize, 1usize, 0usize, 104usize, 69usize];
const FN_199_CALLEES: &[usize] = &[0usize, 28usize, 2usize, 29usize];
const FN_200_CALLEES: &[usize] = &[0usize, 97usize, 102usize, 29usize, 30usize, 2usize, 1usize, 11usize, 1usize, 104usize, 69usize, 1usize, 118usize, 0usize, 0usize, 133usize, 28usize, 134usize, 101usize];
const FN_201_CALLEES: &[usize] = &[0usize, 15usize];
const FN_202_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 27usize, 13usize, 1usize, 104usize, 2usize, 5usize, 135usize];
const FN_203_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 15usize, 27usize, 104usize];
const FN_204_CALLEES: &[usize] = &[0usize, 27usize, 102usize, 2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_206_CALLEES: &[usize] = &[0usize, 20usize];
const FN_207_CALLEES: &[usize] = &[0usize, 27usize, 19usize, 1usize, 1usize, 8usize];
const FN_208_CALLEES: &[usize] = &[0usize];
const FN_209_CALLEES: &[usize] = &[0usize, 79usize, 13usize, 2usize, 1usize, 13usize, 104usize, 1usize, 5usize, 137usize, 102usize];
const FN_210_CALLEES: &[usize] = &[0usize, 104usize];
const FN_211_CALLEES: &[usize] = &[0usize, 107usize];
const FN_212_GLOBALS: &[usize] = &[3usize];
const FN_212_CALLEES: &[usize] = &[0usize, 24usize, 107usize, 22usize, 102usize, 77usize];
const FN_213_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 19usize, 1usize, 13usize, 18usize, 2usize, 5usize, 15usize, 104usize];
const FN_214_GLOBALS: &[usize] = &[3usize];
const FN_214_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 19usize, 1usize, 102usize, 13usize, 2usize, 5usize, 15usize, 104usize];
const FN_215_CALLEES: &[usize] = &[0usize, 19usize];
const FN_216_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 27usize, 19usize];
const FN_217_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 19usize, 1usize, 5usize, 13usize, 8usize, 102usize, 104usize];
const FN_218_CALLEES: &[usize] = &[0usize, 27usize, 1usize, 13usize, 15usize, 104usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 27usize, 19usize, 1usize, 78usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 22usize, 98usize, 24usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 18usize, 13usize];
const FN_231_CALLEES: &[usize] = &[0usize, 13usize, 13usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize];
const FN_233_CALLEES: &[usize] = &[0usize, 27usize, 15usize];
const FN_234_CALLEES: &[usize] = &[0usize, 39usize, 15usize];
const FN_235_CALLEES: &[usize] = &[0usize, 29usize, 15usize];
const FN_236_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 15usize];
const FN_238_CALLEES: &[usize] = &[0usize, 6usize, 15usize];
const FN_239_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 12usize, 138usize, 14usize, 2usize, 31usize, 104usize];
const FN_240_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 128usize];
const FN_241_CALLEES: &[usize] = &[0usize, 9usize, 14usize, 27usize, 12usize, 0usize, 1usize, 104usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 18usize, 27usize, 38usize, 15usize, 1usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 1usize, 102usize];
const FN_245_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 0usize, 102usize, 1usize, 1usize];
const FN_246_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 102usize];
const FN_247_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 11usize, 0usize, 102usize, 1usize];
const FN_248_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 23usize, 102usize];
const FN_249_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 14usize, 1usize, 0usize, 19usize, 13usize, 3usize, 13usize, 104usize, 102usize];
const FN_250_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 16usize, 19usize];
const FN_251_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 1usize, 2usize, 16usize];
const FN_252_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 1usize, 16usize, 14usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 13usize, 104usize, 12usize];
const FN_253_CALLEES: &[usize] = &[0usize, 102usize, 139usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize];
fn bound_adapter_257(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_257(vm, p0, p1, host)
}

const FN_258_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 0usize, 27usize, 19usize, 1usize, 102usize, 13usize, 0usize, 17usize, 114usize, 104usize, 2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 0usize, 27usize, 19usize, 1usize, 5usize, 2usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_260_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 27usize, 19usize, 1usize, 2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 27usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 13usize, 104usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 0usize, 27usize, 19usize, 1usize, 0usize, 104usize, 102usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 0usize, 27usize, 19usize, 1usize, 0usize, 102usize, 104usize];
const FN_264_CALLEES: &[usize] = &[0usize, 136usize];
const FN_265_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 13usize];
const FN_266_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_267_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 13usize];
const FN_268_CALLEES: &[usize] = &[0usize, 32usize, 124usize, 1usize, 102usize, 8usize, 128usize, 13usize];
const FN_269_CALLEES: &[usize] = &[0usize, 124usize, 102usize];
const FN_270_CALLEES: &[usize] = &[0usize, 124usize, 27usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 27usize, 0usize, 4usize, 2usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 124usize, 2usize, 1usize, 0usize, 27usize, 1usize, 123usize, 121usize, 122usize, 140usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 124usize, 3usize, 0usize, 1usize, 0usize, 2usize, 27usize, 0usize, 0usize, 1usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 27usize, 136usize, 11usize, 102usize, 1usize, 139usize, 122usize, 141usize, 138usize];
const FN_275_CALLEES: &[usize] = &[0usize, 122usize, 82usize, 121usize, 13usize, 124usize, 13usize, 104usize, 102usize, 0usize];
const FN_276_CALLEES: &[usize] = &[0usize, 124usize, 82usize, 27usize, 123usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 27usize, 4usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 124usize, 121usize, 122usize, 140usize, 1usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 142usize, 0usize, 12usize, 16usize, 124usize, 27usize, 9usize, 104usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_282_CALLEES: &[usize] = &[0usize, 100usize, 115usize, 7usize, 13usize, 17usize, 0usize, 104usize, 2usize, 4usize, 102usize];
const FN_283_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_284_CALLEES: &[usize] = &[0usize, 121usize, 122usize];
const FN_285_CALLEES: &[usize] = &[0usize, 124usize];
const FN_286_CALLEES: &[usize] = &[0usize, 143usize, 124usize, 27usize, 91usize, 121usize, 122usize];
const FN_287_CALLEES: &[usize] = &[0usize, 124usize, 143usize];
const FN_288_CALLEES: &[usize] = &[0usize, 124usize, 143usize];
const FN_289_CALLEES: &[usize] = &[0usize, 136usize, 2usize, 27usize, 139usize, 124usize];
const FN_290_CALLEES: &[usize] = &[0usize, 27usize, 110usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 27usize, 136usize, 112usize, 11usize, 102usize, 1usize, 2usize, 139usize, 82usize, 117usize, 124usize];
const FN_292_CALLEES: &[usize] = &[0usize, 82usize];
fn bound_adapter_293(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_293(vm, p0, p1, p2, p3, host)
}

const FN_294_CALLEES: &[usize] = &[0usize, 124usize];
const FN_295_CALLEES: &[usize] = &[0usize, 124usize];
const FN_296_CALLEES: &[usize] = &[0usize, 124usize, 1usize, 0usize, 15usize];
const FN_297_CALLEES: &[usize] = &[0usize, 94usize, 1usize, 0usize, 15usize];
const FN_298_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 94usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_CALLEES: &[usize] = &[0usize, 122usize, 124usize, 121usize];
const FN_305_CALLEES: &[usize] = &[0usize, 84usize, 1usize, 0usize, 3usize, 2usize, 0usize, 23usize, 1usize, 12usize, 0usize, 15usize];
const FN_306_CALLEES: &[usize] = &[0usize, 3usize, 124usize, 109usize, 0usize, 5usize, 0usize, 83usize, 94usize, 1usize, 2usize, 6usize, 92usize, 12usize, 0usize, 1usize, 0usize, 15usize, 0usize, 3usize, 1usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 124usize, 0usize, 1usize, 122usize, 0usize, 83usize, 94usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 124usize, 83usize, 0usize, 6usize, 0usize, 1usize, 2usize, 4usize, 0usize, 0usize, 3usize, 1usize];
const FN_309_CALLEES: &[usize] = &[0usize, 3usize, 124usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 5usize];
const FN_310_CALLEES: &[usize] = &[0usize, 27usize, 139usize, 1usize];
const FN_311_CALLEES: &[usize] = &[0usize, 27usize, 139usize, 1usize];
fn bound_adapter_312(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    SubstituteInstance::fn_312(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
}

fn bound_adapter_313(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    SubstituteInstance::fn_313(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
}

fn bound_adapter_314(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    SubstituteInstance::fn_314(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)
}

const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 82usize, 102usize, 1usize, 0usize, 13usize, 104usize, 27usize, 2usize, 1usize, 8usize, 139usize, 7usize, 15usize];
const FN_316_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 27usize, 19usize, 20usize, 13usize, 21usize, 104usize];
const FN_317_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 27usize, 1usize, 5usize, 15usize, 1usize, 104usize];
const FN_318_CALLEES: &[usize] = &[0usize, 124usize, 27usize, 102usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 27usize, 139usize, 1usize];
const FN_320_CALLEES: &[usize] = &[0usize, 124usize, 1usize, 12usize, 0usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 0usize, 0usize, 0usize, 102usize, 1usize, 104usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 124usize, 27usize, 102usize, 139usize, 82usize, 13usize, 13usize, 104usize];
const FN_323_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 121usize, 122usize, 138usize, 123usize];
const FN_324_CALLEES: &[usize] = &[0usize, 124usize, 13usize, 13usize, 104usize, 102usize, 19usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 27usize, 19usize, 1usize, 2usize];
fn bound_adapter_326(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_326(vm, p0, p1, host)
}

fn bound_adapter_327(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_327(vm, p0, p1, host)
}

fn bound_adapter_328(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_328(vm, p0, p1, host)
}

const FN_329_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 2usize, 3usize, 19usize, 77usize, 27usize, 11usize, 85usize, 16usize, 13usize, 0usize, 1usize, 17usize, 13usize, 104usize, 13usize, 15usize, 2usize, 0usize, 11usize, 12usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 11usize, 0usize, 102usize, 27usize, 19usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 13usize, 104usize, 2usize, 1usize];
fn bound_adapter_331(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_331(vm, p0, p1, p2, host)
}

const FN_332_CALLEES: &[usize] = &[0usize, 27usize, 19usize, 1usize, 102usize, 11usize, 3usize, 2usize, 5usize, 2usize, 0usize, 12usize, 0usize, 0usize, 13usize];
const FN_333_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 11usize, 13usize, 0usize, 27usize, 19usize, 16usize, 102usize, 13usize, 104usize, 3usize, 2usize, 0usize, 0usize];
const FN_334_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 13usize, 13usize, 0usize, 27usize, 19usize, 0usize, 104usize, 81usize, 17usize, 18usize];
const FN_335_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 27usize, 11usize, 139usize, 1usize, 18usize, 13usize, 102usize, 82usize, 104usize];
const FN_336_CALLEES: &[usize] = &[0usize, 27usize, 136usize, 11usize, 102usize, 13usize, 1usize, 139usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 139usize, 11usize, 1usize, 1usize, 104usize, 13usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 11usize, 102usize, 1usize, 13usize, 104usize, 139usize, 1usize, 124usize, 82usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 27usize, 11usize, 102usize, 32usize, 139usize, 1usize, 1usize, 124usize, 6usize, 13usize, 13usize, 104usize, 144usize, 5usize, 8usize, 128usize, 99usize, 18usize];
const FN_340_CALLEES: &[usize] = &[0usize, 129usize, 27usize, 136usize, 33usize, 1usize, 139usize];
const FN_341_CALLEES: &[usize] = &[0usize, 27usize, 34usize, 136usize, 33usize, 1usize, 139usize, 11usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 27usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 13usize, 104usize];
const FN_343_CALLEES: &[usize] = &[0usize, 27usize, 136usize, 11usize, 102usize, 13usize, 1usize, 139usize];
const FN_344_CALLEES: &[usize] = &[0usize, 13usize, 27usize, 11usize, 15usize, 139usize, 1usize, 1usize, 104usize, 102usize, 13usize];
fn bound_adapter_345(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_345(vm, p0, p1, p2, p3, host)
}

fn bound_adapter_346(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_346(vm, p0, p1, p2, p3, p4, host)
}

fn bound_adapter_347(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_347(vm, p0, p1, p2, p3, p4, p5, host)
}

fn bound_adapter_348(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_348(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_349_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 1usize, 0usize, 15usize, 0usize, 3usize];
const FN_350_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 124usize];
const FN_351_CALLEES: &[usize] = &[0usize, 118usize, 124usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 2usize, 6usize, 0usize, 92usize, 1usize, 2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 124usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 92usize, 10usize, 11usize, 0usize, 3usize];
const FN_353_CALLEES: &[usize] = &[0usize, 124usize, 0usize, 27usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 124usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 124usize, 0usize, 27usize, 83usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 13usize, 104usize, 1usize, 1usize, 6usize, 27usize, 0usize, 4usize, 139usize, 0usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 124usize, 27usize, 1usize, 102usize, 145usize, 13usize, 13usize, 104usize, 1usize, 0usize];
const FN_358_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 27usize, 139usize, 1usize, 16usize, 1usize, 104usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 124usize, 83usize, 13usize, 0usize, 6usize, 12usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 27usize, 2usize, 3usize, 124usize, 0usize, 110usize, 1usize, 0usize, 0usize, 11usize, 1usize, 1usize];
const FN_360_CALLEES: &[usize] = &[0usize, 124usize, 27usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 123usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 27usize, 3usize, 124usize, 0usize, 113usize, 16usize, 3usize, 6usize, 1usize, 1usize, 104usize, 83usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 3usize, 124usize, 0usize, 83usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 27usize, 1usize, 0usize, 123usize];
fn bound_adapter_363(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    SubstituteInstance::fn_363(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)
}

const FN_364_CALLEES: &[usize] = &[0usize, 122usize, 1usize, 0usize, 94usize, 2usize, 124usize, 0usize];
const FN_365_CALLEES: &[usize] = &[0usize, 122usize, 1usize, 0usize, 124usize, 0usize, 118usize, 1usize];
const FN_366_CALLEES: &[usize] = &[0usize, 124usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 95usize, 0usize, 1usize, 0usize, 3usize];
const FN_367_CALLEES: &[usize] = &[0usize, 27usize, 83usize, 1usize, 124usize, 2usize, 6usize, 0usize, 0usize, 12usize, 0usize, 3usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 124usize, 2usize, 1usize, 1usize, 27usize, 0usize, 1usize, 0usize, 6usize, 102usize, 145usize];
const FN_369_CALLEES: &[usize] = &[0usize, 80usize];
const FN_370_CALLEES: &[usize] = &[102usize];
const FN_388_CALLEES: &[usize] = &[102usize];
const FN_391_CALLEES: &[usize] = &[102usize];
const FN_399_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_404_CALLEES: &[usize] = &[102usize];
const FN_405_CALLEES: &[usize] = &[102usize];
const FN_407_CALLEES: &[usize] = &[102usize];
const FN_408_CALLEES: &[usize] = &[102usize];
const FN_410_CALLEES: &[usize] = &[102usize];
const FN_415_CALLEES: &[usize] = &[132usize];
const FN_419_CALLEES: &[usize] = &[102usize];
const FN_420_CALLEES: &[usize] = &[102usize];
const FN_423_CALLEES: &[usize] = &[102usize];
const FN_424_CALLEES: &[usize] = &[136usize];
const FN_426_CALLEES: &[usize] = &[135usize];
const FN_427_CALLEES: &[usize] = &[102usize];
const FN_437_CALLEES: &[usize] = &[102usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_441_CALLEES: &[usize] = &[124usize, 144usize];
const FN_442_CALLEES: &[usize] = &[143usize];
const FN_443_CALLEES: &[usize] = &[102usize];
const FN_444_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[102usize];
const FN_450_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8c5ae5821044, globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d4366039f549, globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_207d948d3365, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_2cddde1d82d8, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fcd47445bfce, globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_75c4bddc6b24, globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_501d97675baa, globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8e7d6b9dc34a, globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b4757538ddb6, globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d418c788db0f, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: bound_adapter_312, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: bound_adapter_314, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cfde5897e335, globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ae9833b98f54, globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_33c751e4d3f0, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b4cd3d310e73, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b59b0fb6b3f8, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_1cd4e0fe2261, globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_fa4dc0503a8b, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: bound_adapter_313, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b4f689186b4e, globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a80e8f51eb18, globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7322fbc7b187, globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b1e6f64a68c9, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: bound_adapter_363, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_29f39781084f, globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80a2700dc508, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4378ebc74725, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_feae86872b3d, globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_485efa42f931, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f424ded66502, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_554a47e76757, globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d245e17cfb16, globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ffa6ebce549, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_347, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_348, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_35bad47882b3, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_524deee1aeb4, globals: &[], callees: FN_343_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_25739df0feb1, globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_94c88a2903c6, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_92fa18052c43, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_328ca2525ad7, globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d8a1c3db4e50, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8d22ec1cb834, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bf73ed9f7382, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_346, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cc1738e8df7d, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8bbd7728b97b, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a399b3396057, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a8cea86e738a, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_33b2fc4bf28a, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: bound_adapter_293, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_711f33ebbfb1, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: bound_adapter_345, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6622fa28880e, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_08171570a7d2, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_f99da218d0da, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ba96dccaf47, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5f4fb9f2e183, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9bb68ae965b, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_82f90329ff03, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0af41756144f, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5839f7669fdd, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_218b53dab712, globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c322d80e7d4, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5724ff66e1fb, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_2022ad61dbb9, globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: bound_adapter_331, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_46ce1170568e, globals: &[], callees: FN_238_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: crate::ChunkFns::f_ef4eaf847aa4, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fbaa521b0850, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_27aaa3cb9114, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f2340190950c, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ece3b1734d5, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8850b1df958, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_609b70a572c5, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f148b5f5c14f, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e23aae24b862, globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e6ff4c83b62, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6df8689f059b, globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f9ce687d90ae, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7ec8bf846782, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_293ae2a09ea3, globals: &[], callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_28a9f52b5bce, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4cf93470be08, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1acc39445a44, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5230ac976967, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1c0a657afaa, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3c62ec56fda8, globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f90a3e72a759, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_40871f360722, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_67329667d7fd, globals: &[], callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_4f573e6f88cb, globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ca8d871e077c, globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e6ff4c83b62, globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3594571ef794, globals: &[], callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e02bb7a5ce3b, globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_868a5fcb144d, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_94c31aaa12fa, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c56c009f41de, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cfe54f4f1606, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_da603e0969cb, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0364226cb1e8, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da0e89bc9783, globals: &[], callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194f062f76fc, globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7c1b3db89f36, globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4a4ae773c3d4, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1592393fe606, globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_04c43103713a, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_2af4fe9e7d26, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8a603a474721, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_08e07943209e, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_188a11564f14, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d3a85f461ba8, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a70135e4cf19, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_f008f64e784a, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_9b9e4d79c2a8, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_59a0410eeb26, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dcce91d2e133, globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_67f993fba1d7, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b418d4374260, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78753a2673fb, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d9603289a8ca, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ddd48519a13a, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7315cbab4f66, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_798409933840, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f0eeec127848, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bef69406e73c, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c6e97ee70046, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5015758bb709, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3948a84700b8, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_2c680f88091b, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_140fb33a5afe, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_32917fc773d9, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_7d1f4d7fcad4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_fa57b0c2b6ab, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a74c85b451e0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3f75c31e0aa0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_aba70ab0b976, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ffb3b9e53e54, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deffe42432b7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_162b60a1a7e7, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_11c79f5620b0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ea4faf22326d, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a43a5ae7b21f, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_24d45d64e33e, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5591fa286389, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_55b7914f10c8, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c065076ec71a, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_89b68888cc06, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0630896cabfc, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ec7fee50bb79, globals: &[], callees: FN_443_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3abc88984867, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_96f81305eb6c, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_96f81305eb6c, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4647751d7ce5, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c55926dd782d, globals: &[], callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cf4e33c75e7a, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cf4e33c75e7a, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b1d8e3ac9a9f, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cf4e33c75e7a, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_047b1849ed1a, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cf4e33c75e7a, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c9c4551c7a8c, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ddb69a9786ee, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02437646707f, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_460683591453, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be20c4fb76e1, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f4d10bf21ca1, globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e79c4e116bfd, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_bc6c808270d1, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8fa562cbc853, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e79c4e116bfd, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a066517d1222, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3a22b9c298ed, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_eba1e1440330, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_48471b3f133e, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_711d85719404, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b80f92b0d759, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_86b3566ebf56, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a46dcb1ea662, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_eec4186eb87f, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_b6cf541461dc, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a4773ed743de, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6330d70d2baa, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9607d677c9db, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_31af32cb558c, globals: &[], callees: FN_92_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3b6f3fbbb4a3, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f0da2366c908, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7503dfb81265, globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deaf01e451f9, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ea9ae49cf4e8, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a73ab5eebd75, globals: &[], callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b96282108807, globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_419c292e1d24, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_a996482bc1ef, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_806bebbe070b, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1582af309d21, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02dee31d1867, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_013015c130b5, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_028bfdb14936, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f8281821e65, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_287c71e8b52e, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0fef82c2ddad, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_303072035b05, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: bound_adapter_257, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f857090691ce, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d962ba5619b, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a7e3ee110a32, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4f6ca34ef9a3, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d6afbc2ad994, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: bound_adapter_326, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: bound_adapter_327, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: bound_adapter_328, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bae3ae8abdb, globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_241fa345f31b, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5fb930408646, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40c87caa5584, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_24614f7f550b, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_c2b8bb5ac4f9, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_853e96823915, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_853e96823915, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_676808e9a54c, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_90383cde56ba, globals: &[], callees: FN_437_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a1df693f599, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_428301bbe702, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_16b21026a7f2, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0e5bb44a1e78, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ffdee7c93cbe, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3eb654e927a1, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3927290801c7, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d89853f7c7c5, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_49de3a4260ff, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5e048dbe7c1f, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f26f1b9b1ce2, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a4b8b05c5fad, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_45817b7043dc, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fdb0906f56bb, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: crate::ChunkFns::f_a16a8a18d3fb, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_990600c4a836, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_34a49f345dca, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_cd8a1d759898, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7d101c2d913a, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d111f94255c, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c65ede4802f8, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e881702eb44, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a45a26c14c17, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8f0ec661a804, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_0e5bb44a1e78, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0cbcbc1ef76e, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9d92c7701c67, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_005520f212f5, globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_49de3a4260ff, globals: &[], callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e32d590b954e, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_329f5ce01511, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dbe6bf1cc46b, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0fabceb05d99, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b6a8cfd6ecb8, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_671a96cacef8, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f1674ef8dccc, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e75c24ce5706, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b828c3bb90f0, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_70644cf2f7cf, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_7931de08c6d9, globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_64d7099dbc77, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_358231fcf579, globals: &[], callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d421c25ba8cd, globals: &[], callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_22fbbfe4115b, globals: &[], callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1e881702eb44, globals: &[], callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f1d61f915b91, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f6699ee6758d, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_56b1ab258317, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8394947df8a, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a01f25005cd0, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ac9ed96b8296, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8394947df8a, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a01f25005cd0, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3f199480863a, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4374122c356c, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_93af815d1803, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792::ChunkFns::f_7c75ee00bddb, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_db0ffa8054bf, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4ace6e6fdc3c, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_e95ccc3f0b3d, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_96af5b585aea, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_5e4fbe80a2d9, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_e4afd653eea2, globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_163a32094abe, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e86045ad31a0, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_88569aa9a1c6, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_047d303782bf, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a92adf80bbbf, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1d097db891aa, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1e94c8b8eb01, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_616e80fddb7d, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f11d21470a04, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b9084d78e758, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aca28ed8fa04, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_58c4f47d7594, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_888e62342555, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_52731d599874, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bfcee6bdb4da, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d4971c544120, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cd6f86bba78, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9e42a1d834c3, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e4c126eb465c, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_9361c4e9179a, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_22589afa237f, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_61a16d9614ba, globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5e1271fe89af, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3dd4bf2481ba, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_cbe0184bd9b5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1a71d29336df, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c47bb8df9be0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92792_1::ChunkFns::f_8b3529200404, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cb1aa58541c6, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_6f07359304f0, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_92792_2::ChunkFns::f_c1c69edd038d, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c239f066ccbc, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7eb39c01608f, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_79815729aec3, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_16e5e69025c5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_53b864d8a1de, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_470053343055, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_bb85b13eb8ff, globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ce7a44b7f744, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2b59315b7818, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0de929be56dc, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a5a79dab7242, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3002f0cd1024, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d4ef5bbec94, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4ce1c3955399, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_16a5c648c247, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_3002f0cd1024, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_956ac04c06f0, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_a80be209ca01, globals: &[], callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9f6eb86571b2, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80366ba4ed0c, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee190614c423, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_15ed6333638e, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a95199099e27, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_609444ff4048, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f36d2b83b7ff, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6e1bc397641, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee190614c423, globals: &[], callees: FN_440_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1d7de35b2d8a, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_1291541a6166, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7ac932a19aae, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6a8842e4b04, globals: &[], callees: FN_450_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_da48ed3929f4, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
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
    (2229905u128, [0x6e, 0x62, 0x38, 0xe7, 0x01, 0x63, 0x23, 0x95, 0xe2, 0x2d, 0xe9, 0x45, 0x90, 0xb9, 0x7a, 0xe1, 0x60, 0xd0, 0x50, 0xe2, 0xe1, 0xe6, 0xd6, 0x76, 0xea, 0x20, 0xb6, 0x2e, 0x90, 0xb1, 0xf4, 0x2d]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590017410",
    accounting_version: 2u32,
    wasm_sha256: [0x00, 0xf3, 0x38, 0x99, 0xbe, 0x93, 0x29, 0x46, 0x28, 0xab, 0x45, 0x82, 0xf3, 0xd8, 0x35, 0xcd, 0xc5, 0x0f, 0x4e, 0x71, 0xc7, 0xdf, 0xd5, 0x03, 0x71, 0x59, 0x96, 0x2a, 0x0b, 0x6f, 0xaf, 0x62],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
    Box::new(SubstituteInstance { vm })
}

enum TailTarget_i32 {
    Func326(i32, i64),
    Func328(i32, i64),
    Func331(i32, i32, i64),
    Func345(i32, i32, i32, i32),
    Func346(i32, i32, i32, i32, i32),
    Func347(i32, i32, i32, i32, i32, i32),
    Func348(i32, i32, i32, i32, i32, i32),
}

enum TailStep_i32 {
    Done(i32),
    Tail(TailTarget_i32),
}

enum TailTarget_void {
    Func313(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    Func314(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
}

enum TailStep_void {
    Done(()),
    Tail(TailTarget_void),
}

impl SubstituteInstance {
    #[inline(never)]
    fn tail_dispatch_i32(vm: &mut SubstituteVm, mut step_val: TailStep_i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        loop {
            match step_val {
                TailStep_i32::Done(res) => return Ok(res),
                TailStep_i32::Tail(target) => match target {
                    TailTarget_i32::Func326(p0, p1) => step_val = SubstituteInstance::fn_326_step(vm, p0, p1, host)?,
                    TailTarget_i32::Func328(p0, p1) => step_val = SubstituteInstance::fn_328_step(vm, p0, p1, host)?,
                    TailTarget_i32::Func331(p0, p1, p2) => step_val = SubstituteInstance::fn_331_step(vm, p0, p1, p2, host)?,
                    TailTarget_i32::Func345(p0, p1, p2, p3) => step_val = SubstituteInstance::fn_345_step(vm, p0, p1, p2, p3, host)?,
                    TailTarget_i32::Func346(p0, p1, p2, p3, p4) => step_val = SubstituteInstance::fn_346_step(vm, p0, p1, p2, p3, p4, host)?,
                    TailTarget_i32::Func347(p0, p1, p2, p3, p4, p5) => step_val = SubstituteInstance::fn_347_step(vm, p0, p1, p2, p3, p4, p5, host)?,
                    TailTarget_i32::Func348(p0, p1, p2, p3, p4, p5) => step_val = SubstituteInstance::fn_348_step(vm, p0, p1, p2, p3, p4, p5, host)?,
                },
            }
        }
    }

    #[inline(never)]
    fn tail_dispatch_void(vm: &mut SubstituteVm, mut step_val: TailStep_void, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        loop {
            match step_val {
                TailStep_void::Done(res) => return Ok(res),
                TailStep_void::Tail(target) => match target {
                    TailTarget_void::Func313(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10) => step_val = SubstituteInstance::fn_313_step(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?,
                    TailTarget_void::Func314(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12) => step_val = SubstituteInstance::fn_314_step(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?,
                },
            }
        }
    }

}

impl SubstituteInstance {
    fn fn_257(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i32_1 = l0;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l4 = s_i32_0;
    s_i64_0 = l2;
    s_i64_1 = 1i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i64_0 = __t3;
    l5 = s_i64_0;
    s_i32_0 = l0;
    s_i64_1 = l2;
    s_i32_2 = l4;
    s_i64_3 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_i64_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, s_i64_3, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l6 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l6;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l8 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i64_1 = l8;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l9;
            l10 = s_i32_0;
            s_i32_0 = l10;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l2;
    s_i32_2 = l4;
    s_i64_3 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_i64_ret_i32(vm, 1usize, s_i32_0, s_i64_1, s_i32_2, s_i64_3, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l11 = s_i32_0;
    s_i32_0 = l11;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l11;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = l11;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l12;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i64_1 = l13;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = l4;
    s_i64_2 = l5;
    let __t8 = s_i32_0;
    let __t9 = s_i32_1;
    let __t10 = s_i64_2;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func331(__t8, __t9, __t10)), host);
    }

    #[inline(never)]
    fn fn_293(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    let mut s_i64_6: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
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
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
        vm.exit_call();
        __call_res?;
        s_i32_0 = l3;
        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = l3;
        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = l3;
        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 24u32)?;
        l6 = s_i32_0;
        s_i32_0 = l3;
        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 28u32)?;
        l7 = s_i32_0;
        s_i32_0 = l4;
        s_i32_1 = 0i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t0 = __call_res?;
        s_i32_0 = __t0;
        'blk_1: {
            if s_i32_0 != 0 {
                s_i32_0 = 2i32;
                let __t1 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t1, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 1i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t2 = __call_res?;
        s_i32_0 = __t2;
        'blk_2: {
            if s_i32_0 != 0 {
                s_i32_0 = l5;
                s_i32_1 = 65535i32;
                s_i32_0 = ops::i32_and(s_i32_0, s_i32_1);
                let __t3 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 93usize, __t3, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 2i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t4 = __call_res?;
        s_i32_0 = __t4;
        'blk_3: {
            if s_i32_0 != 0 {
                s_i32_0 = 16i32;
                s_i32_1 = 3i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_1, host);
                vm.exit_call();
                let __t5 = __call_res?;
                s_i32_1 = __t5;
                let __t6 = s_i32_0;
                let __t7 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t6, __t7, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 3i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t8 = __call_res?;
        s_i32_0 = __t8;
        'blk_4: {
            if s_i32_0 != 0 {
                s_i32_0 = 14i32;
                let __t9 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t9, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 4i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t10 = __call_res?;
        s_i32_0 = __t10;
        'blk_5: {
            if s_i32_0 != 0 {
                s_i32_0 = 12i32;
                let __t11 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t11, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 5i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t12 = __call_res?;
        s_i32_0 = __t12;
        'blk_6: {
            if s_i32_0 != 0 {
                s_i32_0 = 15i32;
                let __t13 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t13, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 6i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t14 = __call_res?;
        s_i32_0 = __t14;
        'blk_7: {
            if s_i32_0 != 0 {
                s_i32_0 = 16i32;
                s_i32_1 = l0;
                s_i32_2 = l1;
                s_i32_3 = 1i32;
                s_i32_4 = l6;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t15 = __call_res?;
                s_i32_4 = __t15;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                vm.exit_call();
                let __t16 = __call_res?;
                s_i32_1 = __t16;
                let __t17 = s_i32_0;
                let __t18 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t17, __t18, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 7i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t19 = __call_res?;
        s_i32_0 = __t19;
        'blk_8: {
            if s_i32_0 != 0 {
                s_i32_0 = l7;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
                vm.exit_call();
                let __t20 = __call_res?;
                s_i32_0 = __t20;
                l8 = s_i32_0;
                s_i32_0 = 0i32;
                l9 = s_i32_0;
                s_i32_0 = l7;
                l10 = s_i32_0;
                s_i32_0 = l10;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                l11 = s_i32_0;
                s_i32_0 = l10;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l12 = s_i32_0;
                s_i32_0 = 0i32;
                l13 = s_i32_0;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        s_i32_0 = l13;
                        s_i32_1 = l12;
                        s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                        if s_i32_0 != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = l11;
                        s_i32_1 = l13;
                        s_i32_2 = 4i32;
                        s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l14 = s_i32_0;
                        'blk_11: {
                            s_i32_0 = l0;
                            s_i32_1 = l1;
                            s_i32_2 = l2;
                            s_i32_3 = l14;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                            vm.exit_call();
                            let __t21 = __call_res?;
                            s_i32_0 = __t21;
                            l15 = s_i32_0;
                            s_i32_0 = l15;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_0 = __t22;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l9 = s_i32_0;
                                } else {
                                }
                            }
                            s_i32_0 = l8;
                            s_i32_1 = l15;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                        }
                        s_i32_0 = l13;
                        s_i32_1 = 1i32;
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        l13 = s_i32_0;
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                s_i32_0 = l9;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t23 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t23, host);
                    } else {
                        s_i32_0 = 18i32;
                        l16 = s_i32_0;
                        s_i32_0 = 0i32;
                        l17 = s_i32_0;
                        s_i32_0 = l8;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_0, host);
                        vm.exit_call();
                        let __t24 = __call_res?;
                        s_i32_0 = __t24;
                        l18 = s_i32_0;
                        s_i32_0 = 12i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                        vm.exit_call();
                        let __t25 = __call_res?;
                        s_i32_0 = __t25;
                        l19 = s_i32_0;
                        s_i32_0 = l19;
                        s_i32_1 = l16;
                        ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                        s_i32_0 = l19;
                        s_i32_1 = l17;
                        ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                        s_i32_0 = l19;
                        s_i32_1 = l18;
                        ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                        s_i32_0 = l19;
                        l20 = s_i32_0;
                        s_i32_0 = l20;
                        return Ok(s_i32_0);
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 8i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t26 = __call_res?;
        s_i32_0 = __t26;
        'blk_14: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t27 = __call_res?;
                s_i32_3 = __t27;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t28 = __call_res?;
                s_i32_0 = __t28;
                l21 = s_i32_0;
                s_i32_0 = l21;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t29 = __call_res?;
                s_i32_0 = __t29;
                'blk_15: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t30 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t30, host);
                    } else {
                    }
                }
                s_i32_0 = l21;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 18i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t31 = __call_res?;
                s_i32_0 = __t31;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l21;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                        s_i32_1 = l5;
                        s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t32 = __call_res?;
                        s_i32_0 = __t32;
                        l22 = s_i32_0;
                        s_i32_0 = l22;
                        return Ok(s_i32_0);
                    } else {
                    }
                }
                s_i32_0 = l21;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 21i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t33 = __call_res?;
                s_i32_0 = __t33;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l0;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                        s_i32_1 = l21;
                        s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                        s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t34 = __call_res?;
                        s_i32_0 = __t34;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        s_i32_1 = l5;
                        s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t35 = __call_res?;
                        s_i32_0 = __t35;
                        l23 = s_i32_0;
                        s_i32_0 = l23;
                        return Ok(s_i32_0);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 9i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t36 = __call_res?;
        s_i32_0 = __t36;
        'blk_18: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t37 = __call_res?;
                s_i32_3 = __t37;
                let __t38 = s_i32_0;
                let __t39 = s_i32_1;
                let __t40 = s_i32_2;
                let __t41 = s_i32_3;
                l0 = __t38;
                l1 = __t39;
                l2 = __t40;
                l3 = __t41;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 10i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t42 = __call_res?;
        s_i32_0 = __t42;
        'blk_19: {
            if s_i32_0 != 0 {
                s_i32_0 = 17i32;
                s_i32_1 = l0;
                s_i32_2 = l1;
                s_i32_3 = 1i32;
                s_i32_4 = l6;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t43 = __call_res?;
                s_i32_4 = __t43;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                vm.exit_call();
                let __t44 = __call_res?;
                s_i32_1 = __t44;
                let __t45 = s_i32_0;
                let __t46 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t45, __t46, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 11i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t47 = __call_res?;
        s_i32_0 = __t47;
        'blk_20: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l3;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 20u32)?;
                let __t48 = s_i32_0;
                let __t49 = s_i32_1;
                let __t50 = s_i32_2;
                let __t51 = s_i32_3;
                return DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 2usize, __t48, __t49, __t50, __t51, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 12i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 121usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t52 = __call_res?;
        s_i32_0 = __t52;
        'blk_21: {
            if s_i32_0 != 0 {
                s_i32_0 = l4;
                s_i32_1 = 15i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 122usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t53 = __call_res?;
                s_i32_0 = __t53;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_22: {
            if s_i32_0 != 0 {
                s_i32_0 = 0i32;
                let __t54 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t54, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 16i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t55 = __call_res?;
        s_i32_0 = __t55;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i32_0 = l7;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
                vm.exit_call();
                let __t56 = __call_res?;
                s_i32_0 = __t56;
                l24 = s_i32_0;
                s_i32_0 = l7;
                l25 = s_i32_0;
                s_i32_0 = l25;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = l25;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l27 = s_i32_0;
                s_i32_0 = 0i32;
                l28 = s_i32_0;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        s_i32_0 = l28;
                        s_i32_1 = l27;
                        s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                        if s_i32_0 != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = l26;
                        s_i32_1 = l28;
                        s_i32_2 = 4i32;
                        s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l29 = s_i32_0;
                        'blk_26: {
                            s_i32_0 = l24;
                            s_i32_1 = l0;
                            s_i32_2 = l1;
                            s_i32_3 = l2;
                            s_i32_4 = l29;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                            vm.exit_call();
                            let __t57 = __call_res?;
                            s_i32_1 = __t57;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                        }
                        s_i32_0 = l28;
                        s_i32_1 = 1i32;
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        l28 = s_i32_0;
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l3;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 20u32)?;
                s_i32_4 = l24;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_4, host);
                vm.exit_call();
                let __t58 = __call_res?;
                s_i32_4 = __t58;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                vm.exit_call();
                let __t59 = __call_res?;
                s_i32_0 = __t59;
                l30 = s_i32_0;
                s_i32_0 = l30;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                l31 = s_i32_0;
                s_i32_0 = l31;
                return Ok(s_i32_0);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 17i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t60 = __call_res?;
        s_i32_0 = __t60;
        'blk_27: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                let __t61 = s_i32_0;
                let __t62 = s_i32_1;
                let __t63 = s_i32_2;
                let __t64 = s_i32_3;
                return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func345(__t61, __t62, __t63, __t64)), host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 18i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t65 = __call_res?;
        s_i32_0 = __t65;
        'blk_28: {
            if s_i32_0 != 0 {
                vm.deduct_1(host)?;
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t66 = __call_res?;
                s_i32_3 = __t66;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t67 = __call_res?;
                s_i32_0 = __t67;
                l32 = s_i32_0;
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 1i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t68 = __call_res?;
                s_i32_3 = __t68;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t69 = __call_res?;
                s_i32_0 = __t69;
                l33 = s_i32_0;
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 2i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t70 = __call_res?;
                s_i32_3 = __t70;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t71 = __call_res?;
                s_i32_0 = __t71;
                l34 = s_i32_0;
                s_i32_0 = l32;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t72 = __call_res?;
                s_i32_0 = __t72;
                'blk_29: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t73 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t73, host);
                    } else {
                    }
                }
                s_i32_0 = l33;
                s_i32_1 = l34;
                let __t74 = s_i32_0;
                let __t75 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 111usize, __t74, __t75, host);
            } else {
            }
        }
        vm.deduct_1(host)?;
        s_i32_0 = l4;
        s_i32_1 = 19i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t76 = __call_res?;
        s_i32_0 = __t76;
        'blk_30: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = l4;
                s_i32_1 = 20i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t77 = __call_res?;
                s_i32_0 = __t77;
            }
        }
        'blk_31: {
            if s_i32_0 != 0 {
                s_i32_0 = 0i32;
                let __t78 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t78, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 21i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 121usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t79 = __call_res?;
        s_i32_0 = __t79;
        'blk_32: {
            if s_i32_0 != 0 {
                s_i32_0 = l4;
                s_i32_1 = 23i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 122usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t80 = __call_res?;
                s_i32_0 = __t80;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_33: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
                let __t81 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t81, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 24i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t82 = __call_res?;
        s_i32_0 = __t82;
        'blk_34: {
            if s_i32_0 != 0 {
                s_i32_0 = 0i32;
                let __t83 = s_i32_0;
                return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t83, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 25i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t84 = __call_res?;
        s_i32_0 = __t84;
        'blk_35: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l5;
                s_i32_4 = l7;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t85 = __call_res?;
                s_i32_4 = __t85;
                let __t86 = s_i32_0;
                let __t87 = s_i32_1;
                let __t88 = s_i32_2;
                let __t89 = s_i32_3;
                let __t90 = s_i32_4;
                return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func346(__t86, __t87, __t88, __t89, __t90)), host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 26i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t91 = __call_res?;
        s_i32_0 = __t91;
        'blk_36: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l5;
                s_i32_4 = l7;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t92 = __call_res?;
                s_i32_4 = __t92;
                s_i32_5 = l7;
                s_i64_6 = 1i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_5, s_i64_6, host);
                vm.exit_call();
                let __t93 = __call_res?;
                s_i32_5 = __t93;
                let __t94 = s_i32_0;
                let __t95 = s_i32_1;
                let __t96 = s_i32_2;
                let __t97 = s_i32_3;
                let __t98 = s_i32_4;
                let __t99 = s_i32_5;
                return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func347(__t94, __t95, __t96, __t97, __t98, __t99)), host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 27i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t100 = __call_res?;
        s_i32_0 = __t100;
        'blk_37: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t101 = __call_res?;
                s_i32_3 = __t101;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t102 = __call_res?;
                s_i32_0 = __t102;
                l35 = s_i32_0;
                s_i32_0 = l5;
                s_i32_1 = 2564i32;
                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                'blk_38: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 19i32;
                        s_i32_1 = l35;
                        let __t103 = s_i32_0;
                        let __t104 = s_i32_1;
                        return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t103, __t104, host);
                    } else {
                    }
                }
                s_i32_0 = l5;
                s_i32_1 = 2565i32;
                s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                'blk_39: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 20i32;
                        s_i32_1 = 0i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_1, host);
                        vm.exit_call();
                        let __t105 = __call_res?;
                        s_i32_1 = __t105;
                        let __t106 = s_i32_0;
                        let __t107 = s_i32_1;
                        return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t106, __t107, host);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 28i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t108 = __call_res?;
        s_i32_0 = __t108;
        'blk_40: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t109 = __call_res?;
                s_i32_3 = __t109;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t110 = __call_res?;
                s_i32_0 = __t110;
                l36 = s_i32_0;
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = 1i32;
                s_i32_3 = l6;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t111 = __call_res?;
                s_i32_3 = __t111;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t112 = __call_res?;
                s_i32_0 = __t112;
                l37 = s_i32_0;
                s_i32_0 = l36;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t113 = __call_res?;
                s_i32_0 = __t113;
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t114 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t114, host);
                    } else {
                    }
                }
                s_i32_0 = l36;
                s_i32_1 = l37;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 109usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t115 = __call_res?;
                s_i32_0 = __t115;
                'blk_42: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l37;
                    } else {
                        s_i32_0 = 20i32;
                        s_i32_1 = l37;
                        let __t116 = s_i32_0;
                        let __t117 = s_i32_1;
                        return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t116, __t117, host);
                    }
                }
                l38 = s_i32_0;
                s_i32_0 = l38;
                return Ok(s_i32_0);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 29i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t118 = __call_res?;
        s_i32_0 = __t118;
        'blk_43: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = 1i32;
                s_i32_3 = l3;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 20u32)?;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t119 = __call_res?;
                s_i32_0 = __t119;
                l39 = s_i32_0;
                s_i32_0 = l39;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 22i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t120 = __call_res?;
                s_i32_0 = __t120;
                'blk_44: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = 22i32;
                l40 = s_i32_0;
                s_i32_0 = l39;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l41 = s_i32_0;
                s_i32_0 = 16i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                vm.exit_call();
                let __t121 = __call_res?;
                s_i32_0 = __t121;
                l42 = s_i32_0;
                s_i32_0 = l42;
                s_i32_1 = l42;
                s_i32_2 = 16i32;
                s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                s_i32_0 = l42;
                s_i32_1 = 0i32;
                ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                s_i32_0 = l42;
                s_i32_1 = 0i32;
                ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                s_i32_0 = l42;
                s_i32_1 = 1i32;
                ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                s_i32_0 = l42;
                l43 = s_i32_0;
                s_i32_0 = 12i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                vm.exit_call();
                let __t122 = __call_res?;
                s_i32_0 = __t122;
                l44 = s_i32_0;
                s_i32_0 = l44;
                s_i32_1 = l40;
                ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                s_i32_0 = l44;
                s_i32_1 = l41;
                ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                s_i32_0 = l44;
                s_i32_1 = l43;
                ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                s_i32_0 = l44;
                l45 = s_i32_0;
                s_i32_0 = l45;
                return Ok(s_i32_0);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 30i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t123 = __call_res?;
        s_i32_0 = __t123;
        'blk_45: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t124 = __call_res?;
                s_i32_3 = __t124;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t125 = __call_res?;
                s_i32_0 = __t125;
                l46 = s_i32_0;
                s_i32_0 = l46;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t126 = __call_res?;
                s_i32_0 = __t126;
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t127 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t127, host);
                    } else {
                    }
                }
                s_i32_0 = l46;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 22i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t128 = __call_res?;
                s_i32_0 = __t128;
                'blk_47: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = l0;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                s_i32_1 = l46;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                vm.exit_call();
                let __t129 = __call_res?;
                s_i32_0 = __t129;
                l47 = s_i32_0;
                s_i32_0 = l47;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                l48 = s_i32_0;
                s_i32_0 = l48;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                l49 = s_i32_0;
                s_i32_0 = l48;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l50 = s_i32_0;
                s_i32_0 = 0i32;
                l51 = s_i32_0;
                'blk_48: {
                    'blk_49: loop {
                        vm.deduct_1(host)?;
                        s_i32_0 = l51;
                        s_i32_1 = l50;
                        s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                        if s_i32_0 != 0 {
                            break 'blk_48;
                        }
                        s_i32_0 = l49;
                        s_i32_1 = l51;
                        s_i32_2 = 4i32;
                        s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l52 = s_i32_0;
                        'blk_50: {
                            s_i32_0 = l52;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = l3;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 139usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t130 = __call_res?;
                            s_i32_0 = __t130;
                            'blk_51: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l52;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = l53;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                        }
                        s_i32_0 = l51;
                        s_i32_1 = 1i32;
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        l51 = s_i32_0;
                        continue 'blk_49;
                        break 'blk_49;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 31i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t131 = __call_res?;
        s_i32_0 = __t131;
        'blk_52: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t132 = __call_res?;
                s_i32_3 = __t132;
                let __t133 = s_i32_0;
                let __t134 = s_i32_1;
                let __t135 = s_i32_2;
                let __t136 = s_i32_3;
                l0 = __t133;
                l1 = __t134;
                l2 = __t135;
                l3 = __t136;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 32i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t137 = __call_res?;
        s_i32_0 = __t137;
        'blk_53: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = 1i32;
                s_i32_3 = l3;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 20u32)?;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t138 = __call_res?;
                s_i32_0 = __t138;
                l54 = s_i32_0;
                s_i32_0 = l54;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 24i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t139 = __call_res?;
                s_i32_0 = __t139;
                'blk_54: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = 24i32;
                l55 = s_i32_0;
                s_i32_0 = l54;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l56 = s_i32_0;
                s_i32_0 = 16i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                vm.exit_call();
                let __t140 = __call_res?;
                s_i32_0 = __t140;
                l57 = s_i32_0;
                vm.deduct_1(host)?;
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
                s_i32_0 = 12i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                vm.exit_call();
                let __t141 = __call_res?;
                s_i32_0 = __t141;
                l59 = s_i32_0;
                s_i32_0 = l59;
                s_i32_1 = l55;
                ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                s_i32_0 = l59;
                s_i32_1 = l56;
                ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                s_i32_0 = l59;
                s_i32_1 = l58;
                ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                s_i32_0 = l59;
                l60 = s_i32_0;
                s_i32_0 = l60;
                return Ok(s_i32_0);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 33i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t142 = __call_res?;
        s_i32_0 = __t142;
        'blk_55: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = l4;
                s_i32_1 = 34i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t143 = __call_res?;
                s_i32_0 = __t143;
            }
        }
        'blk_56: {
            if s_i32_0 != 0 {
                s_i32_0 = 19i32;
                s_i32_1 = l0;
                s_i32_2 = l1;
                s_i32_3 = 1i32;
                s_i32_4 = l6;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t144 = __call_res?;
                s_i32_4 = __t144;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                vm.exit_call();
                let __t145 = __call_res?;
                s_i32_1 = __t145;
                let __t146 = s_i32_0;
                let __t147 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t146, __t147, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 35i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t148 = __call_res?;
        s_i32_0 = __t148;
        'blk_57: {
            if s_i32_0 != 0 {
                vm.deduct_1(host)?;
                s_i32_0 = 1i32;
            } else {
                vm.deduct_1(host)?;
                s_i32_0 = l4;
                s_i32_1 = 36i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t149 = __call_res?;
                s_i32_0 = __t149;
            }
        }
        'blk_58: {
            if s_i32_0 != 0 {
                s_i32_0 = 20i32;
                s_i32_1 = l0;
                s_i32_2 = l1;
                s_i32_3 = 1i32;
                s_i32_4 = l6;
                s_i64_5 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
                vm.exit_call();
                let __t150 = __call_res?;
                s_i32_4 = __t150;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                vm.exit_call();
                let __t151 = __call_res?;
                s_i32_1 = __t151;
                let __t152 = s_i32_0;
                let __t153 = s_i32_1;
                return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t152, __t153, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 37i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t154 = __call_res?;
        s_i32_0 = __t154;
        'blk_59: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = 1i32;
                s_i32_3 = l6;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t155 = __call_res?;
                s_i32_3 = __t155;
                let __t156 = s_i32_0;
                let __t157 = s_i32_1;
                let __t158 = s_i32_2;
                let __t159 = s_i32_3;
                return DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, __t156, __t157, __t158, __t159, host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 38i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t160 = __call_res?;
        s_i32_0 = __t160;
        'blk_60: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t161 = __call_res?;
                s_i32_3 = __t161;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t162 = __call_res?;
                s_i32_0 = __t162;
                l61 = s_i32_0;
                s_i32_0 = l61;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t163 = __call_res?;
                s_i32_0 = __t163;
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t164 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t164, host);
                    } else {
                    }
                }
                s_i32_0 = l61;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 23i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t165 = __call_res?;
                s_i32_0 = __t165;
                'blk_62: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = l0;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 20u32)?;
                s_i32_1 = l61;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                vm.exit_call();
                let __t166 = __call_res?;
                s_i32_0 = __t166;
                l62 = s_i32_0;
                s_i32_0 = l62;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                'blk_63: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l62;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        s_i32_1 = l1;
                        s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                        s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_64: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = l62;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                l63 = s_i32_0;
                s_i32_0 = l63;
                return Ok(s_i32_0);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 39i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t167 = __call_res?;
        s_i32_0 = __t167;
        'blk_65: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l5;
                s_i32_4 = l7;
                s_i32_5 = l3;
                s_i32_5 = ops::i32_load(vm, 0, s_i32_5, 36u32)?;
                let __t168 = s_i32_0;
                let __t169 = s_i32_1;
                let __t170 = s_i32_2;
                let __t171 = s_i32_3;
                let __t172 = s_i32_4;
                let __t173 = s_i32_5;
                return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func348(__t168, __t169, __t170, __t171, __t172, __t173)), host);
            } else {
            }
        }
        s_i32_0 = l4;
        s_i32_1 = 40i32;
        vm.enter_call()?;
        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
        vm.exit_call();
        let __t174 = __call_res?;
        s_i32_0 = __t174;
        'blk_66: {
            if s_i32_0 != 0 {
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l7;
                s_i64_4 = 0i64;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                vm.exit_call();
                let __t175 = __call_res?;
                s_i32_3 = __t175;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t176 = __call_res?;
                s_i32_0 = __t176;
                l64 = s_i32_0;
                s_i32_0 = l64;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 1i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t177 = __call_res?;
                s_i32_0 = __t177;
                'blk_67: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                        let __t178 = s_i32_0;
                        return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t178, host);
                    } else {
                    }
                }
                s_i32_0 = l64;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 19i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t179 = __call_res?;
                s_i32_0 = __t179;
                'blk_68: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = l64;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                        s_i32_1 = 20i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t180 = __call_res?;
                        s_i32_0 = __t180;
                    }
                }
                'blk_69: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l64;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                        s_i64_1 = 0i64;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t181 = __call_res?;
                        s_i32_0 = __t181;
                        l65 = s_i32_0;
                        s_i32_0 = l65;
                        return Ok(s_i32_0);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    fn fn_312(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l12;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l11;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_2: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l1;
            s_i32_1 = l2;
            s_i32_2 = 1i32;
            s_i32_3 = l12;
            s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l11;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 143usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l12;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
            l14 = s_i32_0;
            s_i64_0 = 1i64;
            s_i32_1 = l11;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            l15 = s_i64_0;
            s_i32_0 = l0;
            s_i32_1 = 2213i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 2199i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 316i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l4;
            s_i32_4 = l5;
            s_i32_5 = l6;
            s_i32_6 = l7;
            s_i32_7 = l8;
            s_i32_8 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 2547i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 12usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i64_1 = l15;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l3;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = l14;
            l16 = s_i32_1;
            s_i32_1 = l13;
            l17 = s_i32_1;
            s_i32_1 = 8i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_1 = __t3;
            l18 = s_i32_1;
            s_i32_1 = l18;
            s_i32_2 = l16;
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = l17;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l18;
            l19 = s_i32_1;
            s_i32_1 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_1 = __t4;
            l20 = s_i32_1;
            s_i32_1 = l20;
            s_i32_2 = l20;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l20;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l20;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l20;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l20;
            s_i32_2 = l19;
            ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
            s_i32_1 = l20;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 145usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l21 = s_i32_0;
            s_i32_0 = l3;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l22 = s_i32_0;
            s_i32_0 = l21;
            l23 = s_i32_0;
            s_i32_0 = l3;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l25 = s_i32_0;
            s_i32_0 = l25;
            s_i32_1 = l22;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l25;
            s_i32_1 = l23;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l25;
            s_i32_1 = l24;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l25;
            l26 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l26;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 16u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 2214i32;
            let __t7 = s_i32_0;
            let __t8 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, __t7, __t8, host);
        } else {
            s_i32_0 = l11;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 16u32)?;
            let __t9 = s_i32_0;
            let __t10 = s_i32_1;
            let __t11 = s_i32_2;
            let __t12 = s_i32_3;
            let __t13 = s_i32_4;
            let __t14 = s_i32_5;
            let __t15 = s_i32_6;
            let __t16 = s_i32_7;
            let __t17 = s_i32_8;
            let __t18 = s_i32_9;
            let __t19 = s_i32_10;
            return SubstituteInstance::tail_dispatch_void(vm, TailStep_void::Tail(TailTarget_void::Func313(__t9, __t10, __t11, __t12, __t13, __t14, __t15, __t16, __t17, __t18, __t19)), host);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    fn fn_313_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i64_12: i64 = 0i64;
    let mut s_i32_13: i32 = 0i32;
    let mut s_i64_13: i64 = 0i64;
    let mut s_i32_14: i32 = 0i32;
    let mut s_i64_14: i64 = 0i64;
    let mut s_i64_15: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = l11;
    s_i32_1 = 15i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 122usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 5usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 24i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 122usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 24u32)?;
    l13 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 28u32)?;
    l14 = s_i32_0;
    s_i32_0 = l11;
    s_i32_1 = 25i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_11 = __t3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 26i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_11 = __t5;
            s_i32_12 = l14;
            s_i64_13 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_12, s_i64_13, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_12 = __t6;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, s_i32_12, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 27i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_11 = __t8;
            s_i32_12 = l14;
            s_i64_13 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_12, s_i64_13, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_12 = __t9;
            s_i32_13 = l14;
            s_i64_14 = 2i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_13, s_i64_14, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_13 = __t10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, s_i32_12, s_i32_13, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_0 = __t11;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l14;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_10 = __t12;
            s_i32_11 = l1;
            s_i32_12 = l2;
            s_i32_13 = 1i32;
            s_i32_14 = l13;
            s_i64_15 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_14, s_i64_15, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_14 = __t13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_11, s_i32_12, s_i32_13, s_i32_14, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_11 = __t14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 29i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 30i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            l15 = s_i32_0;
            s_i32_0 = l1;
            s_i32_1 = l2;
            s_i32_2 = l3;
            s_i32_3 = l15;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l3;
                    s_i32_4 = l4;
                    s_i32_5 = l5;
                    s_i32_6 = l6;
                    s_i32_7 = l7;
                    s_i32_8 = l8;
                    s_i32_9 = l9;
                    s_i32_10 = l15;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = l16;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 22i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l1;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            s_i32_1 = l16;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_0 = __t21;
            l17 = s_i32_0;
            s_i32_0 = l17;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i64(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i64_0 = __t22;
            l18 = s_i64_0;
            s_i32_0 = l0;
            s_i32_1 = 2547i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i64_1 = l18;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 31i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t23 = __call_res?;
    s_i32_0 = __t23;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            s_i64_1 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            l19 = s_i32_0;
            s_i32_0 = l1;
            s_i32_1 = l2;
            s_i32_2 = l3;
            s_i32_3 = l19;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l20 = s_i32_0;
            s_i32_0 = l20;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l3;
                    s_i32_4 = l4;
                    s_i32_5 = l5;
                    s_i32_6 = l6;
                    s_i32_7 = l7;
                    s_i32_8 = l8;
                    vm.deduct_1(host)?;
                    s_i32_9 = l9;
                    s_i32_10 = l19;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = l20;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 22i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 123usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            'blk_13: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l1;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            s_i32_1 = l20;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            l21 = s_i32_0;
            s_i32_0 = l21;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i64(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i64_0 = __t29;
            l22 = s_i64_0;
            s_i32_0 = l0;
            s_i32_1 = 2548i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l19;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i64_1 = l22;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l14;
            s_i64_11 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_10 = __t30;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 32i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t31 = __call_res?;
    s_i32_0 = __t31;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l10;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 33i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 121usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t32 = __call_res?;
    s_i32_0 = __t32;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = l11;
            s_i32_1 = 38i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 122usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t33 = __call_res?;
            s_i32_0 = __t33;
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l11;
            s_i32_11 = l13;
            s_i32_12 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, s_i32_12, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 39i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_0 = __t34;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l12;
            s_i32_11 = l14;
            s_i32_12 = l10;
            s_i32_12 = ops::i32_load(vm, 0, s_i32_12, 36u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, s_i32_11, s_i32_12, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 40i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l14;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_10 = __t36;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(TailStep_void::Done(()));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    fn fn_313(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = SubstituteInstance::fn_313_step(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        SubstituteInstance::tail_dispatch_void(vm, step, host)
    }

    #[inline(never)]
    fn fn_314_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    s_i32_1 = l2;
    s_i32_2 = 1i32;
    s_i32_3 = l11;
    s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 8u32)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 17i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i32_1 = 2203i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l11;
    s_i32_1 = ops::i32_load8_u(vm, 0, s_i32_1, 0u32)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 3usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l11;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 5usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l5;
    s_i32_4 = l6;
    s_i32_5 = l7;
    s_i32_6 = l8;
    s_i32_7 = l9;
    s_i32_8 = l13;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l12;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l11;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
    l14 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_1 = l14;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i64_0 = __t2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t3 = __call_res?;
    s_i32_0 = __t3;
    l15 = s_i32_0;
    s_i32_0 = l15;
    s_i32_1 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 15usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l14;
    l16 = s_i32_0;
    s_i32_0 = l16;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = l16;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l18 = s_i32_0;
    s_i32_0 = 0i32;
    l19 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l19;
            s_i32_1 = l18;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_2;
            }
            s_i32_0 = l17;
            s_i32_1 = l19;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l20 = s_i32_0;
            'blk_4: {
                s_i32_0 = l1;
                s_i32_1 = l2;
                s_i32_2 = 1i32;
                s_i32_3 = l20;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 0u32)?;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t4 = __call_res?;
                s_i32_0 = __t4;
                l21 = s_i32_0;
                s_i32_0 = l21;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 17i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t5 = __call_res?;
                s_i32_0 = __t5;
                'blk_5: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = l0;
                s_i32_1 = 2205i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                __call_res?;
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_3 = l5;
                s_i32_4 = l6;
                s_i32_5 = l7;
                s_i32_6 = l8;
                s_i32_7 = l9;
                s_i32_8 = l21;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
                vm.exit_call();
                __call_res?;
                s_i32_0 = l0;
                s_i32_1 = l20;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                __call_res?;
                s_i32_0 = l15;
                s_i32_1 = l20;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                l22 = s_i32_1;
                s_i32_1 = l21;
                l23 = s_i32_1;
                s_i32_1 = 8i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                vm.exit_call();
                let __t6 = __call_res?;
                s_i32_1 = __t6;
                l24 = s_i32_1;
                s_i32_1 = l24;
                s_i32_2 = l22;
                ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                s_i32_1 = l24;
                s_i32_2 = l23;
                ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                s_i32_1 = l24;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                __call_res?;
            }
            s_i32_0 = l19;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l19 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = l11;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 20u32)?;
    l25 = s_i32_0;
    s_i32_0 = l25;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l26 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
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
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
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
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l31 = s_i32_0;
            s_i32_0 = l31;
            s_i32_1 = l26;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l31;
            s_i32_1 = l28;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l31;
            s_i32_1 = l30;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l31;
            l32 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = 2206i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l25;
            l33 = s_i32_0;
            s_i32_0 = l33;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l34 = s_i32_0;
            s_i32_0 = l33;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = 0i32;
            l36 = s_i32_0;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l36;
                    s_i32_1 = l35;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    if s_i32_0 != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = l34;
                    s_i32_1 = l36;
                    s_i32_2 = 4i32;
                    s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l37 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = l0;
                        s_i32_1 = 2208i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l37;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l38 = s_i32_0;
                        s_i32_0 = l38;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l39 = s_i32_0;
                        s_i32_0 = l38;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        l40 = s_i32_0;
                        s_i32_0 = 0i32;
                        l41 = s_i32_0;
                        'blk_10: {
                            'blk_11: loop {
                                vm.deduct_1(host)?;
                                s_i32_0 = l41;
                                s_i32_1 = l40;
                                s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                                if s_i32_0 != 0 {
                                    break 'blk_10;
                                }
                                s_i32_0 = l39;
                                s_i32_1 = l41;
                                s_i32_2 = 4i32;
                                s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                                s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                l42 = s_i32_0;
                                'blk_12: {
                                    s_i32_0 = l0;
                                    s_i32_1 = l1;
                                    s_i32_2 = l2;
                                    s_i32_3 = l32;
                                    s_i32_4 = l5;
                                    s_i32_5 = l6;
                                    s_i32_6 = l7;
                                    s_i32_7 = l8;
                                    s_i32_8 = l9;
                                    s_i32_9 = l10;
                                    s_i32_10 = l42;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                                    vm.exit_call();
                                    __call_res?;
                                }
                                s_i32_0 = l41;
                                s_i32_1 = 1i32;
                                s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                l41 = s_i32_0;
                                continue 'blk_11;
                                break 'blk_11;
                            }
                        }
                        s_i32_0 = l0;
                        s_i32_1 = 2209i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l37;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                        s_i32_1 = 0i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t11 = __call_res?;
                        s_i32_0 = __t11;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l0;
                                s_i32_1 = 316i32;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                                vm.exit_call();
                                __call_res?;
                            } else {
                                s_i32_0 = l0;
                                s_i32_1 = l1;
                                s_i32_2 = l2;
                                s_i32_3 = l32;
                                s_i32_4 = l5;
                                s_i32_5 = l6;
                                s_i32_6 = l7;
                                s_i32_7 = l8;
                                s_i32_8 = l9;
                                s_i32_9 = l10;
                                s_i32_10 = l37;
                                s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 8u32)?;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                                vm.exit_call();
                                __call_res?;
                            }
                        }
                        s_i32_0 = l0;
                        s_i32_1 = 2210i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    s_i32_0 = l36;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    l36 = s_i32_0;
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = 2207i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
        }
    }
    s_i32_0 = l13;
    l43 = s_i32_0;
    s_i32_0 = l15;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_0, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l44 = s_i32_0;
    s_i32_0 = l4;
    l45 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_0 = __t13;
    l46 = s_i32_0;
    s_i32_0 = l46;
    s_i32_1 = l43;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l46;
    s_i32_1 = l44;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l46;
    s_i32_1 = l45;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l46;
    l47 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l47;
    s_i32_4 = l5;
    s_i32_5 = l6;
    s_i32_6 = l7;
    s_i32_7 = l8;
    s_i32_8 = l9;
    s_i32_9 = l10;
    s_i32_10 = l11;
    s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 24u32)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = 2204i32;
    let __t14 = s_i32_0;
    let __t15 = s_i32_1;
    return DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, __t14, __t15, host).map(TailStep_void::Done);
    }

    fn fn_314(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = SubstituteInstance::fn_314_step(vm, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        SubstituteInstance::tail_dispatch_void(vm, step, host)
    }

    #[inline(never)]
    fn fn_326_step(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 1i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_1, s_i64_2, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_1 = __t0;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l4 = s_i32_0;
    s_i32_0 = 0i32;
    l5 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l5;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i64_0 = __t3;
            l3 = s_i64_0;
            s_i64_0 = l3;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    s_i32_1 = 2205i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    s_i64_2 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i64_1 = __t6;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i32_0 = __t7;
                    l6 = s_i32_0;
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_0 = __t8;
                    l7 = s_i32_0;
                    s_i32_0 = l4;
                    s_i32_1 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    l8 = s_i32_1;
                    s_i32_1 = l7;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    l9 = s_i32_1;
                    s_i32_1 = 8i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_1 = __t9;
                    l10 = s_i32_1;
                    s_i32_1 = l10;
                    s_i32_2 = l8;
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l10;
                    s_i32_2 = l9;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l10;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l7;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_0 = 1i32;
                    l5 = s_i32_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    l11 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l11;
    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
    s_i32_2 = 2241i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i64(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i64_0 = __t11;
    l12 = s_i64_0;
    s_i32_0 = 26i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_1 = l13;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i32_1 = 10i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i32_1 = 10i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i64_1 = 8029462248218124127i64;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l13;
    s_i32_1 = 110i32;
    ops::i32_store8(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i32_1 = 95i32;
    ops::i32_store8(vm, 0, s_i32_0, 25u32, s_i32_1)?;
    s_i32_0 = l13;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 8usize, s_i64_1, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_1 = __t13;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 128usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t14 = __call_res?;
    s_i32_0 = __t14;
    l14 = s_i32_0;
    s_i32_0 = 0i32;
    l15 = s_i32_0;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    l16 = s_i32_0;
    s_i32_0 = l14;
    l17 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_0 = __t16;
    l18 = s_i32_0;
    s_i32_0 = l18;
    s_i32_1 = l15;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l18;
    s_i32_1 = l16;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l18;
    s_i32_1 = l17;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l18;
    l19 = s_i32_0;
    s_i32_0 = l11;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = l19;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t17 = __call_res?;
    s_i32_0 = __t17;
    l20 = s_i32_0;
    s_i32_0 = 0i32;
    l21 = s_i32_0;
    s_i32_0 = 0i32;
    l22 = s_i32_0;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l23 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_0 = __t19;
    l24 = s_i32_0;
    s_i32_0 = l24;
    s_i32_1 = l22;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l24;
    s_i32_1 = l23;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l24;
    l25 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = l14;
    l27 = s_i32_0;
    s_i32_0 = l4;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_0, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_0 = __t20;
    l28 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i32_0 = __t21;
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
    s_i32_0 = l20;
    l31 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t22 = __call_res?;
    s_i32_0 = __t22;
    l32 = s_i32_0;
    s_i32_0 = l32;
    s_i32_1 = l21;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l25;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l26;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l27;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l28;
    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l30;
    ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
    s_i32_0 = l32;
    s_i32_1 = l31;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l32;
    l33 = s_i32_0;
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t23 = __call_res?;
    s_i32_0 = __t23;
    l34 = s_i32_0;
    s_i32_0 = 0i32;
    l35 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l35;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_5;
            }
            s_i32_0 = l0;
            s_i64_1 = l12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i64_0 = __t24;
            l12 = s_i64_0;
            s_i64_0 = l12;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            s_i32_1 = 2212i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = l12;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i64_0 = __t27;
                    l12 = s_i64_0;
                    s_i32_0 = 1i32;
                    l35 = s_i32_0;
                } else {
                    s_i32_0 = l0;
                    s_i64_1 = l12;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t28 = __call_res?;
                    s_i32_0 = __t28;
                    l36 = s_i32_0;
                    s_i32_0 = l34;
                    s_i32_1 = l36;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l36;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l12 = s_i64_0;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = 15i32;
    s_i32_1 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t29 = __call_res?;
    s_i32_2 = __t29;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
    vm.exit_call();
    let __t30 = __call_res?;
    s_i32_3 = __t30;
    l37 = s_i32_3;
    s_i32_3 = l37;
    s_i32_4 = l37;
    s_i32_5 = 16i32;
    s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
    ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
    s_i32_3 = l37;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
    s_i32_3 = l37;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
    s_i32_3 = l37;
    s_i32_4 = 1i32;
    ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
    s_i32_3 = l37;
    s_i32_4 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
    vm.exit_call();
    let __t31 = __call_res?;
    s_i32_4 = __t31;
    l38 = s_i32_4;
    s_i32_4 = l38;
    s_i32_5 = l38;
    s_i32_6 = 16i32;
    s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
    ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
    s_i32_4 = l38;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
    s_i32_4 = l38;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
    s_i32_4 = l38;
    s_i32_5 = 1i32;
    ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
    s_i32_4 = l38;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
    vm.exit_call();
    let __t32 = __call_res?;
    s_i32_5 = __t32;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
    vm.exit_call();
    let __t33 = __call_res?;
    s_i32_6 = __t33;
    l39 = s_i32_6;
    s_i32_6 = l39;
    s_i32_7 = l39;
    s_i32_8 = 16i32;
    s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
    ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
    s_i32_6 = l39;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
    s_i32_6 = l39;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
    s_i32_6 = l39;
    s_i32_7 = 1i32;
    ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
    s_i32_6 = l39;
    s_i32_7 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_7 = __t34;
    l40 = s_i32_7;
    s_i32_7 = l40;
    s_i32_8 = l40;
    s_i32_9 = 16i32;
    s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
    ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
    s_i32_7 = l40;
    s_i32_8 = 0i32;
    ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
    s_i32_7 = l40;
    s_i32_8 = 0i32;
    ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
    s_i32_7 = l40;
    s_i32_8 = 1i32;
    ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
    s_i32_7 = l40;
    s_i32_8 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_8 = __t35;
    l41 = s_i32_8;
    s_i32_8 = l41;
    s_i32_9 = l41;
    s_i32_10 = 16i32;
    s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
    ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
    s_i32_8 = l41;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
    s_i32_8 = l41;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
    s_i32_8 = l41;
    s_i32_9 = 1i32;
    ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
    s_i32_8 = l41;
    s_i32_9 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_9 = __t36;
    vm.deduct_1(host)?;
    l42 = s_i32_9;
    s_i32_9 = l42;
    s_i32_10 = l42;
    s_i32_11 = 16i32;
    s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
    ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
    s_i32_9 = l42;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
    s_i32_9 = l42;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
    s_i32_9 = l42;
    s_i32_10 = 1i32;
    ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
    s_i32_9 = l42;
    s_i32_10 = l33;
    l43 = s_i32_10;
    s_i32_10 = 20i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_10 = __t37;
    l44 = s_i32_10;
    s_i32_10 = l44;
    s_i32_11 = l44;
    s_i32_12 = 16i32;
    s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
    ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
    s_i32_10 = l44;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
    s_i32_10 = l44;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
    s_i32_10 = l44;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
    s_i32_10 = l44;
    s_i32_11 = l43;
    ops::i32_store(vm, 0, s_i32_10, 16u32, s_i32_11)?;
    s_i32_10 = l44;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    let __t38 = __call_res?;
    s_i32_0 = __t38;
    l45 = s_i32_0;
    s_i32_0 = 16i32;
    s_i32_1 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t39 = __call_res?;
    s_i32_2 = __t39;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
    vm.exit_call();
    let __t40 = __call_res?;
    s_i32_3 = __t40;
    l46 = s_i32_3;
    s_i32_3 = l46;
    s_i32_4 = l46;
    s_i32_5 = 16i32;
    s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
    ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
    s_i32_3 = l46;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
    s_i32_3 = l46;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
    s_i32_3 = l46;
    s_i32_4 = 1i32;
    ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
    s_i32_3 = l46;
    s_i32_4 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
    vm.exit_call();
    let __t41 = __call_res?;
    s_i32_4 = __t41;
    l47 = s_i32_4;
    s_i32_4 = l47;
    s_i32_5 = l47;
    s_i32_6 = 16i32;
    s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
    ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
    s_i32_4 = l47;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
    s_i32_4 = l47;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
    s_i32_4 = l47;
    s_i32_5 = 1i32;
    ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
    s_i32_4 = l47;
    s_i32_5 = l19;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_6 = __t42;
    l48 = s_i32_6;
    s_i32_6 = l48;
    s_i32_7 = l48;
    s_i32_8 = 16i32;
    s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
    ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
    s_i32_6 = l48;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
    s_i32_6 = l48;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
    s_i32_6 = l48;
    s_i32_7 = 1i32;
    ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
    s_i32_6 = l48;
    s_i32_7 = l34;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_7, host);
    vm.exit_call();
    let __t43 = __call_res?;
    s_i32_7 = __t43;
    s_i32_8 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
    vm.exit_call();
    let __t44 = __call_res?;
    s_i32_8 = __t44;
    l49 = s_i32_8;
    s_i32_8 = l49;
    s_i32_9 = l49;
    s_i32_10 = 16i32;
    s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
    ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
    s_i32_8 = l49;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
    s_i32_8 = l49;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
    s_i32_8 = l49;
    s_i32_9 = 1i32;
    ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
    s_i32_8 = l49;
    s_i32_9 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
    vm.exit_call();
    let __t45 = __call_res?;
    s_i32_9 = __t45;
    l50 = s_i32_9;
    s_i32_9 = l50;
    s_i32_10 = l50;
    s_i32_11 = 16i32;
    s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
    ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
    s_i32_9 = l50;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
    s_i32_9 = l50;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
    s_i32_9 = l50;
    s_i32_10 = 1i32;
    ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
    s_i32_9 = l50;
    s_i32_10 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
    vm.exit_call();
    let __t46 = __call_res?;
    s_i32_10 = __t46;
    l51 = s_i32_10;
    s_i32_10 = l51;
    s_i32_11 = l51;
    s_i32_12 = 16i32;
    s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
    ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
    s_i32_10 = l51;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
    s_i32_10 = l51;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
    s_i32_10 = l51;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
    s_i32_10 = l51;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    let __t47 = __call_res?;
    s_i32_0 = __t47;
    l52 = s_i32_0;
    s_i32_0 = 17i32;
    s_i32_1 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t48 = __call_res?;
    s_i32_2 = __t48;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
    vm.exit_call();
    let __t49 = __call_res?;
    s_i32_3 = __t49;
    l53 = s_i32_3;
    s_i32_3 = l53;
    s_i32_4 = l53;
    s_i32_5 = 16i32;
    s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
    ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
    s_i32_3 = l53;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
    s_i32_3 = l53;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
    s_i32_3 = l53;
    s_i32_4 = 1i32;
    ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
    s_i32_3 = l53;
    s_i32_4 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
    vm.exit_call();
    let __t50 = __call_res?;
    s_i32_4 = __t50;
    l54 = s_i32_4;
    s_i32_4 = l54;
    s_i32_5 = l54;
    s_i32_6 = 16i32;
    s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
    ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
    s_i32_4 = l54;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
    s_i32_4 = l54;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
    s_i32_4 = l54;
    s_i32_5 = 1i32;
    ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
    s_i32_4 = l54;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
    vm.exit_call();
    let __t51 = __call_res?;
    s_i32_5 = __t51;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
    vm.exit_call();
    let __t52 = __call_res?;
    s_i32_6 = __t52;
    l55 = s_i32_6;
    s_i32_6 = l55;
    s_i32_7 = l55;
    s_i32_8 = 16i32;
    s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
    ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
    s_i32_6 = l55;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
    s_i32_6 = l55;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
    s_i32_6 = l55;
    s_i32_7 = 1i32;
    ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
    s_i32_6 = l55;
    s_i32_7 = l45;
    l56 = s_i32_7;
    s_i32_7 = l52;
    l57 = s_i32_7;
    s_i32_7 = 24i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
    vm.exit_call();
    let __t53 = __call_res?;
    s_i32_7 = __t53;
    l58 = s_i32_7;
    s_i32_7 = l58;
    s_i32_8 = l58;
    s_i32_9 = 16i32;
    s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
    ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = 2i32;
    ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = 2i32;
    ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = 1i32;
    ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = l56;
    ops::i32_store(vm, 0, s_i32_7, 16u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = l57;
    ops::i32_store(vm, 0, s_i32_7, 20u32, s_i32_8)?;
    s_i32_7 = l58;
    s_i32_8 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
    vm.exit_call();
    let __t54 = __call_res?;
    s_i32_8 = __t54;
    l59 = s_i32_8;
    s_i32_8 = l59;
    s_i32_9 = l59;
    s_i32_10 = 16i32;
    s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
    ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
    s_i32_8 = l59;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
    s_i32_8 = l59;
    s_i32_9 = 0i32;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
    s_i32_8 = l59;
    s_i32_9 = 1i32;
    ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
    s_i32_8 = l59;
    s_i32_9 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
    vm.exit_call();
    let __t55 = __call_res?;
    s_i32_9 = __t55;
    l60 = s_i32_9;
    s_i32_9 = l60;
    s_i32_10 = l60;
    s_i32_11 = 16i32;
    s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
    ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
    s_i32_9 = l60;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
    s_i32_9 = l60;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
    s_i32_9 = l60;
    s_i32_10 = 1i32;
    ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
    s_i32_9 = l60;
    s_i32_10 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
    vm.exit_call();
    let __t56 = __call_res?;
    s_i32_10 = __t56;
    l61 = s_i32_10;
    s_i32_10 = l61;
    s_i32_11 = l61;
    s_i32_12 = 16i32;
    s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
    ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
    s_i32_10 = l61;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
    s_i32_10 = l61;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
    s_i32_10 = l61;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
    s_i32_10 = l61;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    let __t57 = __call_res?;
    s_i32_0 = __t57;
    l62 = s_i32_0;
    s_i64_0 = l12;
    l63 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t58 = __call_res?;
    s_i32_0 = __t58;
    l64 = s_i32_0;
    s_i32_0 = l64;
    s_i32_1 = l62;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l64;
    s_i64_1 = l63;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l64;
    l65 = s_i32_0;
    s_i32_0 = l65;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_326(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_326_step(vm, p0, p1, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    fn fn_327(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l2 = s_i64_0;
    s_i64_0 = l2;
    s_i32_1 = l0;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            s_i32_1 = 2240i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            let __t3 = s_i32_0;
            let __t4 = s_i64_1;
            return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func326(__t3, __t4)), host);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 12usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l5 = s_i32_0;
    s_i32_0 = 0i32;
    l6 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l6;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i64_0 = __t7;
            l4 = s_i64_0;
            s_i64_0 = l4;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l4;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            s_i32_1 = 2212i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = l4;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i64_0 = __t10;
                    l4 = s_i64_0;
                    s_i32_0 = 1i32;
                    l6 = s_i32_0;
                } else {
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    l7 = s_i32_0;
                    s_i32_0 = l5;
                    s_i32_1 = l7;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l7;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = 16i32;
    s_i32_1 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_2 = __t12;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_3 = __t13;
    l8 = s_i32_3;
    s_i32_3 = l8;
    s_i32_4 = l8;
    s_i32_5 = 16i32;
    s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
    ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
    s_i32_3 = l8;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
    s_i32_3 = l8;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
    s_i32_3 = l8;
    s_i32_4 = 1i32;
    ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
    s_i32_3 = l8;
    s_i32_4 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
    vm.exit_call();
    let __t14 = __call_res?;
    s_i32_4 = __t14;
    l9 = s_i32_4;
    s_i32_4 = l9;
    s_i32_5 = l9;
    s_i32_6 = 16i32;
    s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
    ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
    s_i32_4 = l9;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
    s_i32_4 = l9;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
    s_i32_4 = l9;
    s_i32_5 = 1i32;
    ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
    s_i32_4 = l9;
    s_i32_5 = l3;
    s_i32_5 = ops::i32_load(vm, 0, s_i32_5, 0u32)?;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_6 = __t15;
    l10 = s_i32_6;
    s_i32_6 = l10;
    s_i32_7 = l10;
    s_i32_8 = 16i32;
    s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
    ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
    s_i32_6 = l10;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
    s_i32_6 = l10;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
    s_i32_6 = l10;
    s_i32_7 = 1i32;
    ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
    s_i32_6 = l10;
    s_i32_7 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_7, host);
    vm.exit_call();
    let __t16 = __call_res?;
    s_i32_7 = __t16;
    s_i32_8 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
    vm.exit_call();
    let __t17 = __call_res?;
    s_i32_8 = __t17;
    l11 = s_i32_8;
    s_i32_8 = l11;
    s_i32_9 = l11;
    s_i32_10 = 16i32;
    s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
    ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
    s_i32_8 = l11;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
    s_i32_8 = l11;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
    s_i32_8 = l11;
    s_i32_9 = 1i32;
    ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
    s_i32_8 = l11;
    s_i32_9 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_9 = __t18;
    l12 = s_i32_9;
    s_i32_9 = l12;
    s_i32_10 = l12;
    s_i32_11 = 16i32;
    s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
    ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
    s_i32_9 = l12;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
    s_i32_9 = l12;
    s_i32_10 = 0i32;
    ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
    s_i32_9 = l12;
    s_i32_10 = 1i32;
    ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
    s_i32_9 = l12;
    s_i32_10 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_10 = __t19;
    l13 = s_i32_10;
    s_i32_10 = l13;
    s_i32_11 = l13;
    s_i32_12 = 16i32;
    s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
    ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
    s_i32_10 = l13;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
    s_i32_10 = l13;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
    s_i32_10 = l13;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
    s_i32_10 = l13;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_0 = __t20;
    l14 = s_i32_0;
    s_i64_0 = l4;
    l15 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i32_0 = __t21;
    l16 = s_i32_0;
    s_i32_0 = l16;
    s_i32_1 = l14;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l16;
    s_i64_1 = l15;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l16;
    l17 = s_i32_0;
    s_i32_0 = l17;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    fn fn_328_step(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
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
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i64_1 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = 4i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l4 = s_i32_0;
    s_i32_0 = 0i32;
    l5 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l5;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i64_0 = __t2;
            l3 = s_i64_0;
            s_i64_0 = l3;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            s_i32_1 = 2458i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l5 = s_i32_0;
                } else {
                    s_i64_0 = l3;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i64_0 = __t5;
                    l3 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    l6 = s_i32_0;
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t7 = __call_res?;
                    s_i64_0 = __t7;
                    l3 = s_i64_0;
                    s_i32_0 = 0i32;
                    l7 = s_i32_0;
                    s_i32_0 = 0i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 81usize, s_i32_0, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_0 = __t8;
                    l8 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l10 = s_i32_0;
                    s_i32_0 = l10;
                    s_i32_1 = l10;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l10;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l10;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l10;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l10;
                    l9 = s_i32_0;
                    s_i64_0 = l3;
                    s_i32_1 = l0;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l3;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            s_i32_1 = 316i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i64_1 = l3;
                            s_i64_2 = 1i64;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_1, s_i64_2, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i64_1 = __t12;
                            s_i32_2 = 316i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i64(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i64_0 = __t13;
                            l3 = s_i64_0;
                        } else {
                            s_i32_0 = l0;
                            s_i64_1 = l3;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t14 = __call_res?;
                            s_i32_0 = __t14;
                            l11 = s_i32_0;
                            s_i32_0 = l0;
                            s_i32_1 = l11;
                            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_0 = __t15;
                            l12 = s_i32_0;
                            s_i32_0 = 1i32;
                            l7 = s_i32_0;
                            s_i32_0 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = l12;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l9 = s_i32_0;
                            s_i32_0 = l12;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l3 = s_i64_0;
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    l13 = s_i32_0;
                    s_i32_0 = l4;
                    s_i32_1 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    l14 = s_i32_1;
                    s_i32_1 = l7;
                    l15 = s_i32_1;
                    s_i32_1 = l8;
                    l16 = s_i32_1;
                    s_i32_1 = l9;
                    l17 = s_i32_1;
                    s_i32_1 = l13;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    l18 = s_i32_1;
                    s_i32_1 = 20i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_1 = __t17;
                    l19 = s_i32_1;
                    s_i32_1 = l19;
                    s_i32_2 = l14;
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l19;
                    s_i32_2 = l15;
                    ops::i32_store8(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l19;
                    s_i32_2 = l16;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l19;
                    s_i32_2 = l17;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l19;
                    s_i32_2 = l18;
                    ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                    s_i32_1 = l19;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l13;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l3 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i64_0 = __t18;
    l3 = s_i64_0;
    s_i32_0 = 0i32;
    l20 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = 20i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i32_0 = __t19;
    l23 = s_i32_0;
    s_i32_0 = l23;
    s_i32_1 = l23;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l23;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l23;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l23;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l23;
    s_i32_1 = l22;
    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
    s_i32_0 = l23;
    l21 = s_i32_0;
    s_i64_0 = l3;
    s_i32_1 = l0;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_0 = __t21;
            s_i32_1 = 316i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_0 = l3;
            s_i64_1 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i64_0 = __t22;
            l3 = s_i64_0;
        } else {
            s_i32_0 = l0;
            s_i64_1 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            l24 = s_i32_0;
            s_i32_0 = 1i32;
            l20 = s_i32_0;
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l25 = s_i32_0;
            s_i32_0 = l24;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = 24i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            l27 = s_i32_0;
            s_i32_0 = l27;
            s_i32_1 = l27;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = 2i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = l25;
            ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i32_1 = l26;
            ops::i32_store(vm, 0, s_i32_0, 20u32, s_i32_1)?;
            s_i32_0 = l27;
            l21 = s_i32_0;
            s_i32_0 = l24;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l3 = s_i64_0;
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l3;
    s_i32_2 = 2457i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i64(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t25 = __call_res?;
    s_i64_0 = __t25;
    l3 = s_i64_0;
    s_i32_0 = 39i32;
    s_i32_1 = l20;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
    vm.exit_call();
    let __t26 = __call_res?;
    s_i32_2 = __t26;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
    vm.exit_call();
    let __t27 = __call_res?;
    s_i32_3 = __t27;
    l28 = s_i32_3;
    s_i32_3 = l28;
    s_i32_4 = l28;
    s_i32_5 = 16i32;
    s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
    ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
    s_i32_3 = l28;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
    s_i32_3 = l28;
    s_i32_4 = 0i32;
    ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
    s_i32_3 = l28;
    s_i32_4 = 1i32;
    ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
    s_i32_3 = l28;
    s_i32_4 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
    vm.exit_call();
    let __t28 = __call_res?;
    s_i32_4 = __t28;
    l29 = s_i32_4;
    s_i32_4 = l29;
    s_i32_5 = l29;
    s_i32_6 = 16i32;
    s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
    ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
    s_i32_4 = l29;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
    s_i32_4 = l29;
    s_i32_5 = 0i32;
    ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
    s_i32_4 = l29;
    s_i32_5 = 1i32;
    ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
    s_i32_4 = l29;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
    vm.exit_call();
    let __t29 = __call_res?;
    s_i32_5 = __t29;
    s_i32_6 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
    vm.exit_call();
    let __t30 = __call_res?;
    s_i32_6 = __t30;
    l30 = s_i32_6;
    s_i32_6 = l30;
    s_i32_7 = l30;
    s_i32_8 = 16i32;
    s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
    ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
    s_i32_6 = l30;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
    s_i32_6 = l30;
    s_i32_7 = 0i32;
    ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
    s_i32_6 = l30;
    s_i32_7 = 1i32;
    ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
    s_i32_6 = l30;
    s_i32_7 = l21;
    s_i32_8 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
    vm.exit_call();
    let __t31 = __call_res?;
    s_i32_8 = __t31;
    l31 = s_i32_8;
    s_i32_8 = l31;
    s_i32_9 = l31;
    s_i32_10 = 16i32;
    s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
    ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
    s_i32_8 = l31;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
    s_i32_8 = l31;
    s_i32_9 = 0i32;
    ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
    s_i32_8 = l31;
    s_i32_9 = 1i32;
    ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
    s_i32_8 = l31;
    s_i32_9 = l4;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_9, host);
    vm.exit_call();
    let __t32 = __call_res?;
    s_i32_9 = __t32;
    s_i32_10 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
    vm.exit_call();
    let __t33 = __call_res?;
    s_i32_10 = __t33;
    l32 = s_i32_10;
    s_i32_10 = l32;
    s_i32_11 = l32;
    s_i32_12 = 16i32;
    s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
    ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
    s_i32_10 = l32;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
    s_i32_10 = l32;
    s_i32_11 = 0i32;
    ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
    s_i32_10 = l32;
    s_i32_11 = 1i32;
    ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
    s_i32_10 = l32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_0 = __t34;
    l33 = s_i32_0;
    s_i64_0 = l3;
    l34 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    l35 = s_i32_0;
    s_i32_0 = l35;
    s_i32_1 = l33;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l35;
    s_i64_1 = l34;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l35;
    l36 = s_i32_0;
    s_i32_0 = l36;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_328(vm: &mut SubstituteVm, p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_328_step(vm, p0, p1, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_331_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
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
    let mut l42: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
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
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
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
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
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
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 86usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l3 = s_i32_0;
            s_i32_0 = 25i32;
            s_i32_1 = l1;
            s_i32_2 = l3;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l4 = s_i32_2;
            s_i32_2 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_2 = __t2;
            l5 = s_i32_2;
            s_i32_2 = l5;
            s_i32_3 = l5;
            s_i32_4 = 16i32;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l5;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l5;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l5;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l5;
            s_i32_3 = l4;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l5;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l6 = s_i32_0;
            s_i32_0 = l3;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l7 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i64_1 = l7;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l9;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 87usize, s_i32_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l10 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l10;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l11 = s_i32_0;
            s_i32_0 = 26i32;
            s_i32_1 = l1;
            s_i32_2 = l10;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l12 = s_i32_2;
            s_i32_2 = l11;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l13 = s_i32_2;
            s_i32_2 = 24i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_2 = __t8;
            l14 = s_i32_2;
            s_i32_2 = l14;
            s_i32_3 = l14;
            s_i32_4 = 16i32;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l14;
            s_i32_3 = 2i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l14;
            s_i32_3 = 2i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l14;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l14;
            s_i32_3 = l12;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l14;
            s_i32_3 = l13;
            ops::i32_store(vm, 0, s_i32_2, 20u32, s_i32_3)?;
            s_i32_2 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l15 = s_i32_0;
            s_i32_0 = l11;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l16 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l17 = s_i32_0;
            s_i32_0 = l17;
            s_i32_1 = l15;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i64_1 = l16;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l17;
            l18 = s_i32_0;
            s_i32_0 = l18;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 88usize, s_i32_0, host);
    vm.exit_call();
    let __t11 = __call_res?;
    s_i32_0 = __t11;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l19 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l19;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            l20 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l20;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            l21 = s_i32_0;
            s_i32_0 = 27i32;
            s_i32_1 = l1;
            s_i32_2 = l19;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l22 = s_i32_2;
            s_i32_2 = l20;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l23 = s_i32_2;
            s_i32_2 = l21;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l24 = s_i32_2;
            s_i32_2 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_2 = __t15;
            l25 = s_i32_2;
            s_i32_2 = l25;
            s_i32_3 = l25;
            s_i32_4 = 16i32;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = 3i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = 3i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = l22;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = l23;
            ops::i32_store(vm, 0, s_i32_2, 20u32, s_i32_3)?;
            s_i32_2 = l25;
            s_i32_3 = l24;
            ops::i32_store(vm, 0, s_i32_2, 24u32, s_i32_3)?;
            s_i32_2 = l25;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            l26 = s_i32_0;
            s_i32_0 = l21;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l27 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            l28 = s_i32_0;
            s_i32_0 = l28;
            s_i32_1 = l26;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l28;
            s_i64_1 = l27;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l28;
            l29 = s_i32_0;
            s_i32_0 = l29;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2562i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l30 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l30;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            l31 = s_i32_0;
            s_i32_0 = 28i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_2 = __t20;
            s_i32_3 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_3 = __t21;
            l32 = s_i32_3;
            s_i32_3 = l32;
            s_i32_4 = l32;
            s_i32_5 = 16i32;
            s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
            ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
            s_i32_3 = l32;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
            s_i32_3 = l32;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
            s_i32_3 = l32;
            s_i32_4 = 1i32;
            ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
            s_i32_3 = l32;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_4 = __t22;
            l33 = s_i32_4;
            s_i32_4 = l33;
            s_i32_5 = l33;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l33;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l33;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l33;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l33;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_5 = __t23;
            s_i32_6 = l31;
            s_i32_6 = ops::i32_load(vm, 0, s_i32_6, 0u32)?;
            l34 = s_i32_6;
            s_i32_6 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_6 = __t24;
            l35 = s_i32_6;
            s_i32_6 = l35;
            s_i32_7 = l35;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l35;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l35;
            s_i32_7 = 1i32;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l35;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l35;
            s_i32_7 = l34;
            ops::i32_store(vm, 0, s_i32_6, 16u32, s_i32_7)?;
            s_i32_6 = l35;
            s_i32_7 = l30;
            s_i32_7 = ops::i32_load(vm, 0, s_i32_7, 0u32)?;
            l36 = s_i32_7;
            s_i32_7 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_7 = __t25;
            l37 = s_i32_7;
            s_i32_7 = l37;
            s_i32_8 = l37;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l37;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l37;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l37;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l37;
            s_i32_8 = l36;
            ops::i32_store(vm, 0, s_i32_7, 16u32, s_i32_8)?;
            s_i32_7 = l37;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_8 = __t26;
            l38 = s_i32_8;
            s_i32_8 = l38;
            s_i32_9 = l38;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l38;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l38;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l38;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l38;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_9 = __t27;
            l39 = s_i32_9;
            s_i32_9 = l39;
            s_i32_10 = l39;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l39;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l39;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l39;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l39;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_10 = __t28;
            l40 = s_i32_10;
            s_i32_10 = l40;
            s_i32_11 = l40;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l40;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l40;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l40;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l40;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l41 = s_i32_0;
            s_i32_0 = l31;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l42 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            l43 = s_i32_0;
            s_i32_0 = l43;
            s_i32_1 = l41;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l43;
            s_i64_1 = l42;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l43;
            l44 = s_i32_0;
            s_i32_0 = l44;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2227i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 12usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            l45 = s_i32_0;
            s_i32_0 = l45;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l46 = s_i64_0;
            s_i64_0 = 4i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
            vm.exit_call();
            let __t32 = __call_res?;
            s_i32_0 = __t32;
            l47 = s_i32_0;
            s_i32_0 = 0i32;
            l48 = s_i32_0;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l48;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l46;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i64_0 = __t33;
                    l46 = s_i64_0;
                    s_i64_0 = l46;
                    s_i32_1 = l0;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l46;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_0 = __t34;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    s_i32_1 = 2228i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l46;
                            s_i64_1 = 1i64;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                            vm.exit_call();
                            let __t36 = __call_res?;
                            s_i64_0 = __t36;
                            l46 = s_i64_0;
                            s_i32_0 = 1i32;
                            l48 = s_i32_0;
                        } else {
                            s_i32_0 = l0;
                            s_i64_1 = l46;
                            s_i32_2 = 2229i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i64(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t37 = __call_res?;
                            s_i64_0 = __t37;
                            l46 = s_i64_0;
                            s_i32_0 = l0;
                            s_i64_1 = l46;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t38 = __call_res?;
                            s_i32_0 = __t38;
                            l49 = s_i32_0;
                            s_i32_0 = l0;
                            s_i32_1 = l49;
                            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t39 = __call_res?;
                            s_i32_0 = __t39;
                            l50 = s_i32_0;
                            s_i32_0 = l47;
                            s_i32_1 = l49;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                            l51 = s_i32_1;
                            s_i32_1 = l50;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                            l52 = s_i32_1;
                            s_i32_1 = 8i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                            vm.exit_call();
                            let __t40 = __call_res?;
                            s_i32_1 = __t40;
                            l53 = s_i32_1;
                            s_i32_1 = l53;
                            s_i32_2 = l51;
                            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                            s_i32_1 = l53;
                            s_i32_2 = l52;
                            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                            s_i32_1 = l53;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l50;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l46 = s_i64_0;
                        }
                    }
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = l47;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = 29i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t41 = __call_res?;
            s_i32_2 = __t41;
            s_i32_3 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
            vm.exit_call();
            let __t42 = __call_res?;
            s_i32_3 = __t42;
            l54 = s_i32_3;
            s_i32_3 = l54;
            s_i32_4 = l54;
            s_i32_5 = 16i32;
            s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
            ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
            s_i32_3 = l54;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
            s_i32_3 = l54;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
            s_i32_3 = l54;
            s_i32_4 = 1i32;
            ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
            s_i32_3 = l54;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t43 = __call_res?;
            s_i32_4 = __t43;
            l55 = s_i32_4;
            s_i32_4 = l55;
            s_i32_5 = l55;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l55;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l55;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l55;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l55;
            s_i32_5 = l45;
            s_i32_5 = ops::i32_load(vm, 0, s_i32_5, 0u32)?;
            vm.deduct_1(host)?;
            s_i32_6 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t44 = __call_res?;
            s_i32_6 = __t44;
            l56 = s_i32_6;
            s_i32_6 = l56;
            s_i32_7 = l56;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l56;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l56;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l56;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l56;
            s_i32_7 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t45 = __call_res?;
            s_i32_7 = __t45;
            l57 = s_i32_7;
            s_i32_7 = l57;
            s_i32_8 = l57;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l57;
            s_i32_8 = 0i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l57;
            s_i32_8 = 0i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l57;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l57;
            s_i32_8 = l47;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_8, host);
            vm.exit_call();
            let __t46 = __call_res?;
            s_i32_8 = __t46;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t47 = __call_res?;
            s_i32_9 = __t47;
            l58 = s_i32_9;
            s_i32_9 = l58;
            s_i32_10 = l58;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l58;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l58;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l58;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l58;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t48 = __call_res?;
            s_i32_10 = __t48;
            l59 = s_i32_10;
            s_i32_10 = l59;
            s_i32_11 = l59;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l59;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l59;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l59;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l59;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_0 = __t49;
            l60 = s_i32_0;
            s_i64_0 = l46;
            l61 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            l62 = s_i32_0;
            s_i32_0 = l62;
            s_i32_1 = l60;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l62;
            s_i64_1 = l61;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l62;
            l63 = s_i32_0;
            s_i32_0 = l63;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2549i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            l64 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l64;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l65 = s_i32_0;
            s_i32_0 = 30i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t53 = __call_res?;
            s_i32_2 = __t53;
            s_i32_3 = l65;
            s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 0u32)?;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i32_4 = __t54;
            l66 = s_i32_4;
            s_i32_4 = l66;
            s_i32_5 = l66;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l66;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l66;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l66;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l66;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
            vm.exit_call();
            let __t55 = __call_res?;
            s_i32_5 = __t55;
            s_i32_6 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t56 = __call_res?;
            s_i32_6 = __t56;
            l67 = s_i32_6;
            s_i32_6 = l67;
            s_i32_7 = l67;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l67;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l67;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l67;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l67;
            s_i32_7 = l64;
            s_i32_7 = ops::i32_load(vm, 0, s_i32_7, 0u32)?;
            l68 = s_i32_7;
            s_i32_7 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t57 = __call_res?;
            s_i32_7 = __t57;
            l69 = s_i32_7;
            vm.deduct_1(host)?;
            s_i32_7 = l69;
            s_i32_8 = l69;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l69;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l69;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l69;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l69;
            s_i32_8 = l68;
            ops::i32_store(vm, 0, s_i32_7, 16u32, s_i32_8)?;
            s_i32_7 = l69;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t58 = __call_res?;
            s_i32_8 = __t58;
            l70 = s_i32_8;
            s_i32_8 = l70;
            s_i32_9 = l70;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l70;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l70;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l70;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l70;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t59 = __call_res?;
            s_i32_9 = __t59;
            l71 = s_i32_9;
            s_i32_9 = l71;
            s_i32_10 = l71;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l71;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l71;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l71;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l71;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t60 = __call_res?;
            s_i32_10 = __t60;
            l72 = s_i32_10;
            s_i32_10 = l72;
            s_i32_11 = l72;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l72;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l72;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l72;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l72;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t61 = __call_res?;
            s_i32_0 = __t61;
            l73 = s_i32_0;
            s_i32_0 = l65;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l74 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t62 = __call_res?;
            s_i32_0 = __t62;
            l75 = s_i32_0;
            s_i32_0 = l75;
            s_i32_1 = l73;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i64_1 = l74;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l75;
            l76 = s_i32_0;
            s_i32_0 = l76;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2550i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t63 = __call_res?;
            s_i32_0 = __t63;
            l77 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l77;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t64 = __call_res?;
            s_i32_0 = __t64;
            l78 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l78;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t65 = __call_res?;
            s_i32_0 = __t65;
            l79 = s_i32_0;
            s_i32_0 = 31i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t66 = __call_res?;
            s_i32_2 = __t66;
            s_i32_3 = l78;
            s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 0u32)?;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t67 = __call_res?;
            s_i32_4 = __t67;
            l80 = s_i32_4;
            s_i32_4 = l80;
            s_i32_5 = l80;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l80;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l80;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l80;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l80;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
            vm.exit_call();
            let __t68 = __call_res?;
            s_i32_5 = __t68;
            s_i32_6 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t69 = __call_res?;
            s_i32_6 = __t69;
            l81 = s_i32_6;
            s_i32_6 = l81;
            s_i32_7 = l81;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l81;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l81;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l81;
            vm.deduct_1(host)?;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l81;
            s_i32_7 = l77;
            s_i32_7 = ops::i32_load(vm, 0, s_i32_7, 0u32)?;
            l82 = s_i32_7;
            s_i32_7 = l79;
            s_i32_7 = ops::i32_load(vm, 0, s_i32_7, 0u32)?;
            l83 = s_i32_7;
            s_i32_7 = 24i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t70 = __call_res?;
            s_i32_7 = __t70;
            l84 = s_i32_7;
            s_i32_7 = l84;
            s_i32_8 = l84;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = 2i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = 2i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = l82;
            ops::i32_store(vm, 0, s_i32_7, 16u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = l83;
            ops::i32_store(vm, 0, s_i32_7, 20u32, s_i32_8)?;
            s_i32_7 = l84;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t71 = __call_res?;
            s_i32_8 = __t71;
            l85 = s_i32_8;
            s_i32_8 = l85;
            s_i32_9 = l85;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l85;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l85;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l85;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l85;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t72 = __call_res?;
            s_i32_9 = __t72;
            l86 = s_i32_9;
            s_i32_9 = l86;
            s_i32_10 = l86;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l86;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l86;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l86;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l86;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t73 = __call_res?;
            s_i32_10 = __t73;
            l87 = s_i32_10;
            s_i32_10 = l87;
            s_i32_11 = l87;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l87;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l87;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l87;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l87;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t74 = __call_res?;
            s_i32_0 = __t74;
            l88 = s_i32_0;
            s_i32_0 = l79;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l89 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t75 = __call_res?;
            s_i32_0 = __t75;
            l90 = s_i32_0;
            s_i32_0 = l90;
            s_i32_1 = l88;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l90;
            s_i64_1 = l89;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l90;
            l91 = s_i32_0;
            s_i32_0 = l91;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2233i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 12usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t76 = __call_res?;
            s_i32_0 = __t76;
            l92 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l92;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t77 = __call_res?;
            s_i32_0 = __t77;
            l93 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = l93;
            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t78 = __call_res?;
            s_i64_0 = __t78;
            l94 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t79 = __call_res?;
            s_i32_0 = __t79;
            l96 = s_i32_0;
            s_i32_0 = l96;
            s_i32_1 = l96;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l96;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l96;
            l95 = s_i32_0;
            s_i64_0 = l94;
            s_i32_1 = l0;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l94;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t80 = __call_res?;
                    s_i32_0 = __t80;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 19usize, s_i32_0, host);
                    vm.exit_call();
                    let __t81 = __call_res?;
                    s_i32_0 = __t81;
                    s_i32_1 = 316i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = l94;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t82 = __call_res?;
                    s_i64_0 = __t82;
                    vm.deduct_1(host)?;
                    l94 = s_i64_0;
                } else {
                    s_i32_0 = l0;
                    s_i64_1 = l94;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t83 = __call_res?;
                    s_i32_0 = __t83;
                    vm.deduct_1(host)?;
                    l97 = s_i32_0;
                    s_i32_0 = l97;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = 20i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
                    vm.exit_call();
                    let __t84 = __call_res?;
                    s_i32_0 = __t84;
                    l99 = s_i32_0;
                    s_i32_0 = l99;
                    s_i32_1 = l99;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = l98;
                    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
                    s_i32_0 = l99;
                    l95 = s_i32_0;
                    s_i32_0 = l97;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l94 = s_i64_0;
                }
            }
            s_i32_0 = 32i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t85 = __call_res?;
            s_i32_2 = __t85;
            s_i32_3 = l93;
            s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 0u32)?;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t86 = __call_res?;
            s_i32_4 = __t86;
            l100 = s_i32_4;
            s_i32_4 = l100;
            s_i32_5 = l100;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l100;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l100;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l100;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l100;
            s_i32_5 = l92;
            s_i32_5 = ops::i32_load(vm, 0, s_i32_5, 0u32)?;
            s_i32_6 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t87 = __call_res?;
            s_i32_6 = __t87;
            l101 = s_i32_6;
            s_i32_6 = l101;
            s_i32_7 = l101;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l101;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l101;
            s_i32_7 = 0i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l101;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l101;
            s_i32_7 = l95;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t88 = __call_res?;
            s_i32_8 = __t88;
            l102 = s_i32_8;
            s_i32_8 = l102;
            s_i32_9 = l102;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l102;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l102;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l102;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l102;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t89 = __call_res?;
            s_i32_9 = __t89;
            l103 = s_i32_9;
            s_i32_9 = l103;
            s_i32_10 = l103;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l103;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l103;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l103;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l103;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t90 = __call_res?;
            s_i32_10 = __t90;
            l104 = s_i32_10;
            s_i32_10 = l104;
            s_i32_11 = l104;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l104;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l104;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l104;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l104;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t91 = __call_res?;
            s_i32_0 = __t91;
            l105 = s_i32_0;
            s_i64_0 = l94;
            l106 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t92 = __call_res?;
            s_i32_0 = __t92;
            l107 = s_i32_0;
            s_i32_0 = l107;
            s_i32_1 = l105;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l107;
            s_i64_1 = l106;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l107;
            l108 = s_i32_0;
            s_i32_0 = l108;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2234i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t93 = __call_res?;
            s_i32_0 = __t93;
            l109 = s_i32_0;
            s_i32_0 = 33i32;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t94 = __call_res?;
            s_i32_2 = __t94;
            s_i32_3 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
            vm.exit_call();
            let __t95 = __call_res?;
            s_i32_3 = __t95;
            l110 = s_i32_3;
            s_i32_3 = l110;
            s_i32_4 = l110;
            s_i32_5 = 16i32;
            s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
            ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
            s_i32_3 = l110;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
            s_i32_3 = l110;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
            s_i32_3 = l110;
            s_i32_4 = 1i32;
            ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
            s_i32_3 = l110;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t96 = __call_res?;
            s_i32_4 = __t96;
            l111 = s_i32_4;
            s_i32_4 = l111;
            s_i32_5 = l111;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l111;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l111;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l111;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l111;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
            vm.exit_call();
            let __t97 = __call_res?;
            s_i32_5 = __t97;
            s_i32_6 = l109;
            vm.deduct_1(host)?;
            s_i32_6 = ops::i32_load(vm, 0, s_i32_6, 0u32)?;
            l112 = s_i32_6;
            s_i32_6 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t98 = __call_res?;
            s_i32_6 = __t98;
            l113 = s_i32_6;
            s_i32_6 = l113;
            s_i32_7 = l113;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l113;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l113;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l113;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l113;
            s_i32_7 = l112;
            ops::i32_store(vm, 0, s_i32_6, 16u32, s_i32_7)?;
            s_i32_6 = l113;
            s_i32_7 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t99 = __call_res?;
            s_i32_7 = __t99;
            l114 = s_i32_7;
            s_i32_7 = l114;
            s_i32_8 = l114;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l114;
            s_i32_8 = 0i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l114;
            s_i32_8 = 0i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l114;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l114;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t100 = __call_res?;
            s_i32_8 = __t100;
            l115 = s_i32_8;
            s_i32_8 = l115;
            s_i32_9 = l115;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l115;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l115;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l115;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l115;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t101 = __call_res?;
            s_i32_9 = __t101;
            l116 = s_i32_9;
            s_i32_9 = l116;
            s_i32_10 = l116;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l116;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l116;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l116;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l116;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t102 = __call_res?;
            s_i32_10 = __t102;
            l117 = s_i32_10;
            s_i32_10 = l117;
            s_i32_11 = l117;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l117;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l117;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l117;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l117;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t103 = __call_res?;
            s_i32_0 = __t103;
            l118 = s_i32_0;
            s_i32_0 = l109;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l119 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t104 = __call_res?;
            s_i32_0 = __t104;
            l120 = s_i32_0;
            s_i32_0 = l120;
            s_i32_1 = l118;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l120;
            s_i64_1 = l119;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l120;
            l121 = s_i32_0;
            s_i32_0 = l121;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2235i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i32_1 = 2236i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l1;
                    s_i32_1 = 2237i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l1;
                            s_i32_1 = 2551i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            s_i64_0 = l2;
            l122 = s_i64_0;
            s_i32_0 = l1;
            s_i32_1 = 2551i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i64_1 = l122;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t105 = __call_res?;
                    s_i32_0 = __t105;
                    l127 = s_i32_0;
                    s_i32_0 = l0;
                    s_i32_1 = l127;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t106 = __call_res?;
                    s_i32_0 = __t106;
                    l128 = s_i32_0;
                    s_i32_0 = l127;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l125 = s_i32_0;
                    s_i32_0 = 1i32;
                    l126 = s_i32_0;
                    s_i32_0 = l128;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l123 = s_i32_0;
                    s_i32_0 = 1i32;
                    l124 = s_i32_0;
                    s_i32_0 = l128;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l122 = s_i64_0;
                } else {
                    s_i32_0 = l0;
                    s_i64_1 = l122;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 16usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t107 = __call_res?;
                    s_i32_0 = __t107;
                    l129 = s_i32_0;
                    s_i32_0 = l0;
                    s_i32_1 = l129;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t108 = __call_res?;
                    s_i32_0 = __t108;
                    l130 = s_i32_0;
                    s_i32_0 = l129;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l123 = s_i32_0;
                    s_i32_0 = 1i32;
                    l124 = s_i32_0;
                    s_i32_0 = l130;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l125 = s_i32_0;
                    s_i32_0 = 1i32;
                    l126 = s_i32_0;
                    s_i32_0 = l130;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l122 = s_i64_0;
                }
            }
            s_i32_0 = l1;
            vm.deduct_1(host)?;
            s_i32_1 = 2235i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = 34i32;
                } else {
                    s_i32_0 = l1;
                    s_i32_1 = 2236i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            s_i32_0 = l1;
                            s_i32_1 = 2237i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 36i32;
                                } else {
                                    s_i32_0 = 37i32;
                                }
                            }
                        }
                    }
                }
            }
            l131 = s_i32_0;
            s_i32_0 = l131;
            s_i32_1 = 0i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 0usize, host);
            vm.exit_call();
            let __t109 = __call_res?;
            s_i32_2 = __t109;
            s_i32_3 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_3, host);
            vm.exit_call();
            let __t110 = __call_res?;
            s_i32_3 = __t110;
            l132 = s_i32_3;
            s_i32_3 = l132;
            s_i32_4 = l132;
            s_i32_5 = 16i32;
            s_i32_4 = ops::i32_add(s_i32_4, s_i32_5);
            ops::i32_store(vm, 0, s_i32_3, 0u32, s_i32_4)?;
            s_i32_3 = l132;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 4u32, s_i32_4)?;
            s_i32_3 = l132;
            s_i32_4 = 0i32;
            ops::i32_store(vm, 0, s_i32_3, 8u32, s_i32_4)?;
            s_i32_3 = l132;
            s_i32_4 = 1i32;
            ops::i32_store(vm, 0, s_i32_3, 12u32, s_i32_4)?;
            s_i32_3 = l132;
            s_i32_4 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_4, host);
            vm.exit_call();
            let __t111 = __call_res?;
            s_i32_4 = __t111;
            l133 = s_i32_4;
            s_i32_4 = l133;
            s_i32_5 = l133;
            s_i32_6 = 16i32;
            s_i32_5 = ops::i32_add(s_i32_5, s_i32_6);
            ops::i32_store(vm, 0, s_i32_4, 0u32, s_i32_5)?;
            s_i32_4 = l133;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 4u32, s_i32_5)?;
            s_i32_4 = l133;
            s_i32_5 = 0i32;
            ops::i32_store(vm, 0, s_i32_4, 8u32, s_i32_5)?;
            s_i32_4 = l133;
            s_i32_5 = 1i32;
            ops::i32_store(vm, 0, s_i32_4, 12u32, s_i32_5)?;
            s_i32_4 = l133;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_unit_ret_i32(vm, 1usize, host);
            vm.exit_call();
            let __t112 = __call_res?;
            s_i32_5 = __t112;
            s_i32_6 = l124;
            s_i32_6 = ops::i32_eqz(s_i32_6);
            'blk_25: {
                if s_i32_6 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_6 = l123;
            l134 = s_i32_6;
            s_i32_6 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_6, host);
            vm.exit_call();
            let __t113 = __call_res?;
            s_i32_6 = __t113;
            l135 = s_i32_6;
            s_i32_6 = l135;
            s_i32_7 = l135;
            s_i32_8 = 16i32;
            s_i32_7 = ops::i32_add(s_i32_7, s_i32_8);
            ops::i32_store(vm, 0, s_i32_6, 0u32, s_i32_7)?;
            s_i32_6 = l135;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 4u32, s_i32_7)?;
            s_i32_6 = l135;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 8u32, s_i32_7)?;
            s_i32_6 = l135;
            s_i32_7 = 1i32;
            ops::i32_store(vm, 0, s_i32_6, 12u32, s_i32_7)?;
            s_i32_6 = l135;
            s_i32_7 = l134;
            ops::i32_store(vm, 0, s_i32_6, 16u32, s_i32_7)?;
            s_i32_6 = l135;
            s_i32_7 = l126;
            s_i32_7 = ops::i32_eqz(s_i32_7);
            'blk_26: {
                if s_i32_7 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_7 = l125;
            l136 = s_i32_7;
            s_i32_7 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_7, host);
            vm.exit_call();
            let __t114 = __call_res?;
            s_i32_7 = __t114;
            l137 = s_i32_7;
            s_i32_7 = l137;
            s_i32_8 = l137;
            s_i32_9 = 16i32;
            s_i32_8 = ops::i32_add(s_i32_8, s_i32_9);
            ops::i32_store(vm, 0, s_i32_7, 0u32, s_i32_8)?;
            s_i32_7 = l137;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 4u32, s_i32_8)?;
            s_i32_7 = l137;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 8u32, s_i32_8)?;
            s_i32_7 = l137;
            s_i32_8 = 1i32;
            ops::i32_store(vm, 0, s_i32_7, 12u32, s_i32_8)?;
            s_i32_7 = l137;
            s_i32_8 = l136;
            ops::i32_store(vm, 0, s_i32_7, 16u32, s_i32_8)?;
            s_i32_7 = l137;
            s_i32_8 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_8, host);
            vm.exit_call();
            let __t115 = __call_res?;
            s_i32_8 = __t115;
            l138 = s_i32_8;
            s_i32_8 = l138;
            s_i32_9 = l138;
            s_i32_10 = 16i32;
            s_i32_9 = ops::i32_add(s_i32_9, s_i32_10);
            ops::i32_store(vm, 0, s_i32_8, 0u32, s_i32_9)?;
            s_i32_8 = l138;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 4u32, s_i32_9)?;
            s_i32_8 = l138;
            s_i32_9 = 0i32;
            ops::i32_store(vm, 0, s_i32_8, 8u32, s_i32_9)?;
            s_i32_8 = l138;
            s_i32_9 = 1i32;
            ops::i32_store(vm, 0, s_i32_8, 12u32, s_i32_9)?;
            s_i32_8 = l138;
            s_i32_9 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_9, host);
            vm.exit_call();
            let __t116 = __call_res?;
            s_i32_9 = __t116;
            l139 = s_i32_9;
            s_i32_9 = l139;
            s_i32_10 = l139;
            s_i32_11 = 16i32;
            s_i32_10 = ops::i32_add(s_i32_10, s_i32_11);
            ops::i32_store(vm, 0, s_i32_9, 0u32, s_i32_10)?;
            s_i32_9 = l139;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 4u32, s_i32_10)?;
            s_i32_9 = l139;
            s_i32_10 = 0i32;
            ops::i32_store(vm, 0, s_i32_9, 8u32, s_i32_10)?;
            s_i32_9 = l139;
            s_i32_10 = 1i32;
            ops::i32_store(vm, 0, s_i32_9, 12u32, s_i32_10)?;
            s_i32_9 = l139;
            s_i32_10 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_10, host);
            vm.exit_call();
            let __t117 = __call_res?;
            s_i32_10 = __t117;
            l140 = s_i32_10;
            s_i32_10 = l140;
            s_i32_11 = l140;
            s_i32_12 = 16i32;
            s_i32_11 = ops::i32_add(s_i32_11, s_i32_12);
            ops::i32_store(vm, 0, s_i32_10, 0u32, s_i32_11)?;
            s_i32_10 = l140;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 4u32, s_i32_11)?;
            s_i32_10 = l140;
            s_i32_11 = 0i32;
            ops::i32_store(vm, 0, s_i32_10, 8u32, s_i32_11)?;
            s_i32_10 = l140;
            s_i32_11 = 1i32;
            ops::i32_store(vm, 0, s_i32_10, 12u32, s_i32_11)?;
            s_i32_10 = l140;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            let __t118 = __call_res?;
            s_i32_0 = __t118;
            l141 = s_i32_0;
            s_i64_0 = l122;
            l142 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t119 = __call_res?;
            s_i32_0 = __t119;
            l143 = s_i32_0;
            s_i32_0 = l143;
            s_i32_1 = l141;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l143;
            s_i64_1 = l142;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l143;
            l144 = s_i32_0;
            s_i32_0 = l144;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2552i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i32_1 = 2459i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 17usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t120 = __call_res?;
            s_i32_0 = __t120;
            l145 = s_i32_0;
            s_i32_0 = l1;
            s_i32_1 = 2552i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_29: {
                if s_i32_0 != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l146 = s_i32_0;
            s_i32_0 = l146;
            s_i32_1 = 0i32;
            s_i32_2 = l145;
            s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
            l147 = s_i32_2;
            s_i32_2 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
            vm.exit_call();
            let __t121 = __call_res?;
            s_i32_2 = __t121;
            l148 = s_i32_2;
            s_i32_2 = l148;
            s_i32_3 = l148;
            s_i32_4 = 16i32;
            vm.deduct_1(host)?;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l148;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l148;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l148;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l148;
            s_i32_3 = l147;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l148;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t122 = __call_res?;
            s_i32_0 = __t122;
            l149 = s_i32_0;
            s_i32_0 = l145;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l150 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_0, host);
            vm.exit_call();
            let __t123 = __call_res?;
            s_i32_0 = __t123;
            l151 = s_i32_0;
            s_i32_0 = l151;
            s_i32_1 = l149;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l151;
            s_i64_1 = l150;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l151;
            l152 = s_i32_0;
            s_i32_0 = l152;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_1 = 2456i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i64_1 = l2;
            let __t124 = s_i32_0;
            let __t125 = s_i64_1;
            return Ok(TailStep_i32::Tail(TailTarget_i32::Func328(__t124, __t125)));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    fn fn_331(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_331_step(vm, p0, p1, p2, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_345_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = l3;
    l6 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = 0i32;
    l9 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l9;
            s_i32_1 = l8;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l7;
            s_i32_1 = l9;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i32_0 = l10;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                s_i32_1 = 15i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t0 = __call_res?;
                s_i32_0 = __t0;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l10;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 40u32)?;
                        s_i64_1 = 0i64;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                        vm.exit_call();
                        let __t1 = __call_res?;
                        s_i32_0 = __t1;
                        l11 = s_i32_0;
                        s_i32_0 = l11;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
                        vm.exit_call();
                        let __t2 = __call_res?;
                        s_i32_0 = __t2;
                        l12 = s_i32_0;
                        s_i32_0 = l11;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        l13 = s_i32_0;
                        s_i32_0 = l13;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = l13;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        l15 = s_i32_0;
                        s_i32_0 = 0i32;
                        l16 = s_i32_0;
                        'blk_5: {
                            'blk_6: loop {
                                vm.deduct_1(host)?;
                                s_i32_0 = l16;
                                s_i32_1 = l15;
                                s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                                if s_i32_0 != 0 {
                                    break 'blk_5;
                                }
                                s_i32_0 = l14;
                                s_i32_1 = l16;
                                s_i32_2 = 4i32;
                                s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                                s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                l17 = s_i32_0;
                                'blk_7: {
                                    s_i32_0 = l12;
                                    s_i32_1 = l0;
                                    s_i32_2 = l1;
                                    s_i32_3 = 1i32;
                                    s_i32_4 = l17;
                                    s_i32_4 = ops::i32_load(vm, 0, s_i32_4, 0u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                                    vm.exit_call();
                                    let __t3 = __call_res?;
                                    s_i32_1 = __t3;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 13usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                }
                                s_i32_0 = l16;
                                s_i32_1 = 1i32;
                                s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                l16 = s_i32_0;
                                continue 'blk_6;
                                break 'blk_6;
                            }
                        }
                        s_i32_0 = l5;
                        s_i32_1 = l11;
                        s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
                        l18 = s_i32_1;
                        s_i32_1 = l0;
                        s_i32_2 = l1;
                        s_i32_3 = 1i32;
                        s_i32_4 = l11;
                        s_i32_4 = ops::i32_load(vm, 0, s_i32_4, 8u32)?;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                        vm.exit_call();
                        let __t4 = __call_res?;
                        s_i32_1 = __t4;
                        l19 = s_i32_1;
                        s_i32_1 = l12;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 104usize, s_i32_1, host);
                        vm.exit_call();
                        let __t5 = __call_res?;
                        s_i32_1 = __t5;
                        l20 = s_i32_1;
                        s_i32_1 = 12i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                        vm.exit_call();
                        let __t6 = __call_res?;
                        s_i32_1 = __t6;
                        l21 = s_i32_1;
                        s_i32_1 = l21;
                        s_i32_2 = l18;
                        ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                        s_i32_1 = l21;
                        s_i32_2 = l19;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l21;
                        s_i32_2 = l20;
                        ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                        s_i32_1 = l21;
                        l22 = s_i32_1;
                        s_i32_1 = 20i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                        vm.exit_call();
                        let __t7 = __call_res?;
                        s_i32_1 = __t7;
                        l23 = s_i32_1;
                        s_i32_1 = l23;
                        s_i32_2 = l23;
                        s_i32_3 = 16i32;
                        s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                        ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                        s_i32_1 = l23;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l23;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                        s_i32_1 = l23;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                        s_i32_1 = l23;
                        s_i32_2 = l22;
                        ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                        s_i32_1 = l23;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 145usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t8 = __call_res?;
                        s_i32_0 = __t8;
                        l5 = s_i32_0;
                    } else {
                    }
                }
            }
            s_i32_0 = l9;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l9 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    l24 = s_i32_0;
    s_i32_0 = 0i32;
    l25 = s_i32_0;
    s_i32_0 = l3;
    l26 = s_i32_0;
    s_i32_0 = l26;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = l26;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l28 = s_i32_0;
    s_i32_0 = 0i32;
    l29 = s_i32_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l29;
            s_i32_1 = l28;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_8;
            }
            s_i32_0 = l27;
            s_i32_1 = l29;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l30 = s_i32_0;
            'blk_10: {
                s_i32_0 = l30;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = l31;
                s_i32_1 = 12i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t10 = __call_res?;
                s_i32_0 = __t10;
                'blk_11: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = l31;
                        s_i32_1 = 13i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t11 = __call_res?;
                        s_i32_0 = __t11;
                    }
                }
                'blk_12: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l0;
                        s_i32_1 = l1;
                        s_i32_2 = 1i32;
                        s_i32_3 = l30;
                        s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 24u32)?;
                        s_i64_4 = 0i64;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                        vm.exit_call();
                        let __t12 = __call_res?;
                        s_i32_3 = __t12;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                        vm.exit_call();
                        let __t13 = __call_res?;
                        s_i32_0 = __t13;
                        l32 = s_i32_0;
                        s_i32_0 = l30;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 28u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                        s_i64_1 = 0i64;
                        s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                        'blk_13: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l0;
                                s_i32_1 = l1;
                                s_i32_2 = l2;
                                s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
                                l33 = s_i32_2;
                                s_i32_2 = l4;
                                l34 = s_i32_2;
                                s_i32_2 = l5;
                                l35 = s_i32_2;
                                s_i32_2 = 12i32;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
                                vm.exit_call();
                                let __t14 = __call_res?;
                                s_i32_2 = __t14;
                                l36 = s_i32_2;
                                s_i32_2 = l36;
                                s_i32_3 = l33;
                                ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
                                s_i32_2 = l36;
                                s_i32_3 = l34;
                                ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
                                s_i32_2 = l36;
                                s_i32_3 = l35;
                                ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
                                s_i32_2 = l36;
                                s_i32_3 = l30;
                                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 28u32)?;
                                s_i64_4 = 0i64;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
                                vm.exit_call();
                                let __t15 = __call_res?;
                                s_i32_3 = __t15;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                                vm.exit_call();
                                let __t16 = __call_res?;
                                s_i32_0 = __t16;
                                l37 = s_i32_0;
                                s_i32_0 = l37;
                                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                s_i32_1 = 1i32;
                                vm.enter_call()?;
                                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                                vm.exit_call();
                                let __t17 = __call_res?;
                                s_i32_0 = __t17;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                        l25 = s_i32_0;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_0 = l4;
                        s_i32_1 = l30;
                        s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
                        l38 = s_i32_1;
                        s_i32_1 = l32;
                        l39 = s_i32_1;
                        s_i32_1 = 8i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                        vm.exit_call();
                        let __t18 = __call_res?;
                        s_i32_1 = __t18;
                        l40 = s_i32_1;
                        s_i32_1 = l40;
                        s_i32_2 = l38;
                        ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                        s_i32_1 = l40;
                        s_i32_2 = l39;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l40;
                        l41 = s_i32_1;
                        s_i32_1 = 20i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                        vm.exit_call();
                        let __t19 = __call_res?;
                        s_i32_1 = __t19;
                        l42 = s_i32_1;
                        s_i32_1 = l42;
                        s_i32_2 = l42;
                        s_i32_3 = 16i32;
                        s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                        ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                        s_i32_1 = l42;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l42;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                        s_i32_1 = l42;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                        s_i32_1 = l42;
                        s_i32_2 = l41;
                        ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                        s_i32_1 = l42;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 145usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t20 = __call_res?;
                        s_i32_0 = __t20;
                        l4 = s_i32_0;
                        s_i32_0 = 0i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_0, host);
                        vm.exit_call();
                        let __t21 = __call_res?;
                        s_i32_0 = __t21;
                        l24 = s_i32_0;
                    } else {
                        s_i32_0 = l0;
                        s_i32_1 = l1;
                        s_i32_2 = l2;
                        s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
                        l43 = s_i32_2;
                        s_i32_2 = l4;
                        l44 = s_i32_2;
                        s_i32_2 = l5;
                        l45 = s_i32_2;
                        s_i32_2 = 12i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
                        vm.exit_call();
                        let __t22 = __call_res?;
                        s_i32_2 = __t22;
                        l46 = s_i32_2;
                        s_i32_2 = l46;
                        s_i32_3 = l43;
                        ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
                        s_i32_2 = l46;
                        s_i32_3 = l44;
                        ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
                        s_i32_2 = l46;
                        s_i32_3 = l45;
                        ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
                        s_i32_2 = l46;
                        s_i32_3 = l30;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                        vm.exit_call();
                        let __t23 = __call_res?;
                        s_i32_0 = __t23;
                        l47 = s_i32_0;
                        s_i32_0 = l47;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                        s_i32_1 = 1i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t24 = __call_res?;
                        s_i32_0 = __t24;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                                l25 = s_i32_0;
                            } else {
                            }
                        }
                        s_i32_0 = l47;
                        l24 = s_i32_0;
                    }
                }
            }
            s_i32_0 = l29;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l29 = s_i32_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = l25;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            let __t25 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t25, host).map(TailStep_i32::Done);
        } else {
            s_i32_0 = l24;
            l48 = s_i32_0;
            s_i32_0 = l48;
            return Ok(TailStep_i32::Done(s_i32_0));
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    fn fn_345(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_345_step(vm, p0, p1, p2, p3, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_346_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l4;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l5 = s_i32_0;
    s_i32_0 = l5;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            let __t2 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t2, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2524i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l6;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2529i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2531i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 5i32;
            let __t3 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t3, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2532i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 2i32;
            let __t4 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t4, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2543i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l3;
            s_i32_1 = 2572i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 7i32;
            let __t5 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t5, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2559i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 92usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 20i32;
                    s_i32_1 = l5;
                    let __t7 = s_i32_0;
                    let __t8 = s_i32_1;
                    return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t7, __t8, host).map(TailStep_i32::Done);
                } else {
                    s_i32_0 = l5;
                }
            }
            l7 = s_i32_0;
            s_i32_0 = l7;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2566i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2569i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 2i32;
            let __t9 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t9, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2585i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 16i32;
            s_i32_1 = l5;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            s_i64_2 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_1 = __t10;
            let __t11 = s_i32_0;
            let __t12 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t11, __t12, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2610i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = 12i32;
            let __t13 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t13, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2611i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 9i32;
            let __t14 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t14, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2612i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = 13i32;
            let __t15 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t15, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2613i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 14i32;
            let __t16 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t16, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2616i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 20i32;
            s_i32_1 = l5;
            let __t17 = s_i32_0;
            let __t18 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t17, __t18, host).map(TailStep_i32::Done);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    fn fn_346(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_346_step(vm, p0, p1, p2, p3, p4, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_347_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l4;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l6 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l5;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l7 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            let __t4 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t4, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
        } else {
            s_i32_0 = l6;
        }
    }
    l8 = s_i32_0;
    s_i32_0 = l3;
    s_i32_1 = 2518i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2523i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l9;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2527i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2528i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l10 = s_i32_0;
            s_i32_0 = l10;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2533i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2540i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 2i32;
            let __t6 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t6, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2546i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l8;
            l11 = s_i32_0;
            s_i32_0 = l11;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2553i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2555i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = l8;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 90usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 20i32;
                    s_i32_1 = l8;
                    let __t8 = s_i32_0;
                    let __t9 = s_i32_1;
                    return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t8, __t9, host).map(TailStep_i32::Done);
                } else {
                    s_i32_0 = l8;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = l12;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2556i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2558i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = 20i32;
            s_i32_1 = l8;
            let __t10 = s_i32_0;
            let __t11 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t10, __t11, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2560i32;
    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 2561i32;
            s_i32_0 = ops::i32_le_u(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 20i32;
            s_i32_1 = l6;
            let __t12 = s_i32_0;
            let __t13 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t12, __t13, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2563i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    let __t15 = s_i32_0;
                    return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t15, host).map(TailStep_i32::Done);
                } else {
                }
            }
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 13i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = 19i32;
                    s_i32_1 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_1, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_1 = __t17;
                    let __t18 = s_i32_0;
                    let __t19 = s_i32_1;
                    return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t18, __t19, host).map(TailStep_i32::Done);
                } else {
                }
            }
            s_i32_0 = 19i32;
            s_i32_1 = l6;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            s_i64_2 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_1, s_i64_2, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_1 = __t20;
            let __t21 = s_i32_0;
            let __t22 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t21, __t22, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2570i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                } else {
                    s_i32_0 = l6;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                }
            }
            l13 = s_i32_0;
            s_i32_0 = l13;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2571i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    let __t26 = s_i32_0;
                    return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t26, host).map(TailStep_i32::Done);
                } else {
                    s_i32_0 = 20i32;
                    s_i32_1 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                    s_i64_2 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_1, s_i64_2, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_1 = __t27;
                    let __t28 = s_i32_0;
                    let __t29 = s_i32_1;
                    return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t28, __t29, host).map(TailStep_i32::Done);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2581i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l7;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    let __t32 = s_i32_0;
                    return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t32, host).map(TailStep_i32::Done);
                } else {
                    s_i32_0 = 17i32;
                    s_i32_1 = l6;
                    let __t33 = s_i32_0;
                    let __t34 = s_i32_1;
                    return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t33, __t34, host).map(TailStep_i32::Done);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2582i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l3;
            s_i32_1 = 2583i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            let __t35 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t35, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2609i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = 20i32;
            s_i32_1 = 11i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_1, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_1 = __t36;
            let __t37 = s_i32_0;
            let __t38 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t37, __t38, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2614i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = 16i32;
            s_i32_1 = l8;
            let __t39 = s_i32_0;
            let __t40 = s_i32_1;
            return DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 107usize, __t39, __t40, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 2615i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_32: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t41 = __call_res?;
            s_i32_0 = __t41;
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t42 = __call_res?;
                    s_i32_0 = __t42;
                } else {
                    s_i32_0 = l6;
                }
            }
            l14 = s_i32_0;
            s_i32_0 = l14;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    fn fn_347(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_347_step(vm, p0, p1, p2, p3, p4, p5, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_348_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l4;
    s_i64_4 = 0i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_3 = __t0;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l6 = s_i32_0;
    s_i32_0 = l6;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            let __t3 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t3, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = l5;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            let __t4 = s_i32_0;
            return DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, __t4, host).map(TailStep_i32::Done);
        } else {
        }
    }
    s_i32_0 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 82usize, s_i32_0, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l7 = s_i32_0;
    s_i32_0 = l5;
    l8 = s_i32_0;
    s_i32_0 = l8;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = l8;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = 0i32;
    l11 = s_i32_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_4;
            }
            s_i32_0 = l9;
            s_i32_1 = l11;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l12 = s_i32_0;
            'blk_6: {
                s_i32_0 = l2;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l13 = s_i32_0;
                s_i32_0 = l12;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l13;
                        s_i32_1 = l12;
                        s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
                        l14 = s_i32_1;
                        s_i32_1 = l0;
                        s_i32_2 = l1;
                        s_i32_3 = 1i32;
                        s_i32_4 = l12;
                        s_i32_4 = ops::i32_load(vm, 0, s_i32_4, 8u32)?;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                        vm.exit_call();
                        let __t6 = __call_res?;
                        s_i32_1 = __t6;
                        l15 = s_i32_1;
                        s_i32_1 = 8i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
                        vm.exit_call();
                        let __t7 = __call_res?;
                        s_i32_1 = __t7;
                        l16 = s_i32_1;
                        s_i32_1 = l16;
                        s_i32_2 = l14;
                        ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                        s_i32_1 = l16;
                        s_i32_2 = l15;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l16;
                        l17 = s_i32_1;
                        s_i32_1 = 20i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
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
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                        s_i32_1 = l18;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                        s_i32_1 = l18;
                        s_i32_2 = 1i32;
                        ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                        s_i32_1 = l18;
                        s_i32_2 = l17;
                        ops::i32_store(vm, 0, s_i32_1, 16u32, s_i32_2)?;
                        s_i32_1 = l18;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 145usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t9 = __call_res?;
                        s_i32_0 = __t9;
                        l13 = s_i32_0;
                    } else {
                    }
                }
                s_i32_0 = l0;
                s_i32_1 = l1;
                s_i32_2 = l2;
                s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 0u32)?;
                l19 = s_i32_2;
                s_i32_2 = l13;
                l20 = s_i32_2;
                s_i32_2 = l2;
                s_i32_2 = ops::i32_load(vm, 0, s_i32_2, 8u32)?;
                l21 = s_i32_2;
                s_i32_2 = 12i32;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_2, host);
                vm.exit_call();
                let __t10 = __call_res?;
                s_i32_2 = __t10;
                l22 = s_i32_2;
                s_i32_2 = l22;
                s_i32_3 = l19;
                ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
                s_i32_2 = l22;
                s_i32_3 = l20;
                ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
                s_i32_2 = l22;
                s_i32_3 = l21;
                ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
                s_i32_2 = l22;
                s_i32_3 = l12;
                s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 16u32)?;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                vm.exit_call();
                let __t11 = __call_res?;
                s_i32_0 = __t11;
                l23 = s_i32_0;
                s_i32_0 = l7;
                s_i32_1 = l23;
                vm.enter_call()?;
                let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 111usize, s_i32_0, s_i32_1, host);
                vm.exit_call();
                let __t12 = __call_res?;
                s_i32_0 = __t12;
                l7 = s_i32_0;
            }
            s_i32_0 = l11;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l11 = s_i32_0;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = l3;
    s_i32_1 = 1i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            s_i32_1 = l0;
            s_i32_2 = l1;
            s_i32_3 = l2;
            s_i32_4 = l4;
            s_i64_5 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_4, s_i64_5, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_4 = __t13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 3usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_1 = __t14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 111usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            l7 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l7;
    l24 = s_i32_0;
    s_i32_0 = l24;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_348(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_348_step(vm, p0, p1, p2, p3, p4, p5, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_363(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i64_12: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = l11;
    s_i32_1 = 0i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l12;
            s_i32_2 = 0i32;
            s_i32_1 = ops::i32_ne(s_i32_1, s_i32_2);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 3usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l4;
            s_i32_2 = l5;
            s_i32_3 = l6;
            s_i32_4 = l12;
            s_i32_5 = l10;
            s_i32_5 = ops::i32_load(vm, 0, s_i32_5, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 2i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 28usize, s_i32_1, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_1 = __t3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 15usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 3i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2578i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 2673i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l6;
            s_i32_2 = l4;
            s_i32_3 = l5;
            s_i32_4 = 0i32;
            s_i64_5 = 8589980641i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l10;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = l16;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = l16;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l18 = s_i32_0;
            s_i32_0 = 0i32;
            l19 = s_i32_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l19;
                    s_i32_1 = l18;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    if s_i32_0 != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = l17;
                    s_i32_1 = l19;
                    s_i32_2 = 4i32;
                    s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l20 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = l0;
                        s_i32_1 = 2219i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l0;
                        s_i32_1 = l6;
                        s_i32_2 = l4;
                        s_i32_3 = l5;
                        s_i32_4 = 0i32;
                        s_i64_5 = 8589980641i64;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l0;
                        s_i32_1 = 209i32;
                        s_i32_2 = l20;
                        s_i64_2 = ops::i64_load(vm, 0, s_i32_2, 0u32)?;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l0;
                        s_i32_1 = 209i32;
                        s_i32_2 = l20;
                        s_i64_2 = ops::i64_load(vm, 0, s_i32_2, 8u32)?;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = l0;
                        s_i32_1 = 2220i32;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    s_i32_0 = l19;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    l19 = s_i32_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = 2579i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 4i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l10;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l21 = s_i32_0;
            s_i32_0 = l0;
            s_i32_1 = 2219i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l6;
            s_i32_2 = l4;
            s_i32_3 = l5;
            s_i32_4 = 0i32;
            s_i64_5 = 8589980641i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 209i32;
            s_i32_2 = l21;
            s_i64_2 = ops::i64_load(vm, 0, s_i32_2, 0u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 209i32;
            s_i32_2 = l21;
            s_i64_2 = ops::i64_load(vm, 0, s_i32_2, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = 2220i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 5i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 203i32;
            s_i32_2 = l12;
            s_i64_2 = ops::i64_extend_i32_u(s_i32_2);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i64_2, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 6i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2578i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l4;
            s_i32_4 = l5;
            s_i32_5 = l6;
            s_i32_6 = l7;
            s_i32_7 = l8;
            s_i32_8 = l1;
            s_i32_9 = l2;
            s_i32_10 = 1i32;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_11 = __t8;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_8 = __t9;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l15;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = l22;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l24 = s_i32_0;
            s_i32_0 = 0i32;
            l25 = s_i32_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l25;
                    s_i32_1 = l24;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    if s_i32_0 != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = l23;
                    s_i32_1 = l25;
                    s_i32_2 = 4i32;
                    s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = l0;
                        s_i32_1 = l1;
                        s_i32_2 = l2;
                        s_i32_3 = l3;
                        s_i32_4 = l4;
                        s_i32_5 = l5;
                        s_i32_6 = l6;
                        s_i32_7 = l7;
                        s_i32_8 = l8;
                        s_i32_9 = l9;
                        s_i32_10 = l26;
                        vm.enter_call()?;
                        let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    s_i32_0 = l25;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    l25 = s_i32_0;
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = 2579i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 7i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2215i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l15;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = 0i64;
            l27 = s_i64_0;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l27;
                    s_i32_1 = l15;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_15;
                    }
                    s_i64_0 = l27;
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l0;
                            s_i32_1 = 312i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                        }
                    }
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l3;
                    s_i32_4 = l4;
                    s_i32_5 = l5;
                    s_i32_6 = l6;
                    s_i32_7 = l7;
                    s_i32_8 = l8;
                    s_i32_9 = l9;
                    s_i32_10 = l15;
                    s_i64_11 = l27;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_10 = __t11;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l27;
                    s_i64_1 = 1i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i64_i64_ret_i64(vm, 1usize, s_i64_0, s_i64_1, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i64_0 = __t12;
                    l27 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = 2216i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 8i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_0 = __t13;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2547i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_10 = __t14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l12;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 9i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t15 = __call_res?;
    s_i32_0 = __t15;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2548i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_10 = __t16;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l12;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_void(vm, 0usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 1i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_10 = __t17;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 10i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2580i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            vm.deduct_1(host)?;
            s_i32_3 = l4;
            s_i32_4 = l5;
            s_i32_5 = l6;
            s_i32_6 = l7;
            s_i32_7 = l8;
            s_i32_8 = l1;
            s_i32_9 = l2;
            s_i32_10 = 1i32;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_11 = __t19;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_8 = __t20;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_10 = __t21;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 11i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t22 = __call_res?;
    s_i32_0 = __t22;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2202i32;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l14;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 316i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l4;
                    s_i32_4 = l5;
                    s_i32_5 = l6;
                    s_i32_6 = l7;
                    s_i32_7 = l8;
                    s_i32_8 = l1;
                    s_i32_9 = l2;
                    s_i32_10 = 1i32;
                    s_i32_11 = l14;
                    s_i64_12 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_11 = __t23;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_8 = __t24;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 7usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 12i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t25 = __call_res?;
    s_i32_0 = __t25;
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2198i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l4;
            s_i32_4 = l5;
            s_i32_5 = l6;
            s_i32_6 = l7;
            s_i32_7 = l8;
            s_i32_8 = l1;
            s_i32_9 = l2;
            s_i32_10 = 1i32;
            s_i32_11 = l14;
            s_i64_12 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_11 = __t26;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_8 = __t27;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l15;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 316i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l3;
                    s_i32_4 = l4;
                    s_i32_5 = l5;
                    s_i32_6 = l6;
                    s_i32_7 = l7;
                    s_i32_8 = l8;
                    s_i32_9 = l9;
                    s_i32_10 = l15;
                    s_i64_11 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
                    vm.exit_call();
                    let __t28 = __call_res?;
                    s_i32_10 = __t28;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 13i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t29 = __call_res?;
    s_i32_0 = __t29;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i32_1 = l2;
            s_i32_2 = 1i32;
            s_i32_3 = l14;
            s_i64_4 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_3, s_i64_4, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_3 = __t30;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            l28 = s_i32_0;
            s_i32_0 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 17i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t32 = __call_res?;
            s_i32_0 = __t32;
            'blk_26: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = l0;
            s_i32_1 = 2199i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l12;
            s_i32_2 = 0i32;
            s_i32_1 = ops::i32_ne(s_i32_1, s_i32_2);
            l29 = s_i32_1;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            l30 = s_i32_1;
            s_i32_1 = 8i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 102usize, s_i32_1, host);
            vm.exit_call();
            let __t33 = __call_res?;
            s_i32_1 = __t33;
            l31 = s_i32_1;
            s_i32_1 = l31;
            s_i32_2 = l29;
            ops::i32_store8(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l31;
            s_i32_2 = l30;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l31;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 5usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l4;
            s_i32_4 = l5;
            s_i32_5 = l6;
            s_i32_6 = l7;
            s_i32_7 = l8;
            s_i32_8 = l28;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t34 = __call_res?;
            s_i32_10 = __t34;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l11;
    s_i32_1 = 14i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 124usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            s_i32_1 = 2201i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l14;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = 316i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 1usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                    s_i32_0 = l0;
                    s_i32_1 = l1;
                    s_i32_2 = l2;
                    s_i32_3 = l4;
                    s_i32_4 = l5;
                    s_i32_5 = l6;
                    s_i32_6 = l7;
                    s_i32_7 = l8;
                    s_i32_8 = l1;
                    s_i32_9 = l2;
                    s_i32_10 = 1i32;
                    s_i32_11 = l14;
                    s_i64_12 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_11, s_i64_12, host);
                    vm.exit_call();
                    let __t36 = __call_res?;
                    s_i32_11 = __t36;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_8, s_i32_9, s_i32_10, s_i32_11, host);
                    vm.exit_call();
                    let __t37 = __call_res?;
                    s_i32_8 = __t37;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            s_i32_0 = l0;
            s_i32_1 = l10;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l0;
            s_i32_1 = l1;
            s_i32_2 = l2;
            s_i32_3 = l3;
            s_i32_4 = l4;
            s_i32_5 = l5;
            s_i32_6 = l6;
            s_i32_7 = l7;
            s_i32_8 = l8;
            s_i32_9 = l9;
            s_i32_10 = l15;
            s_i64_11 = 0i64;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_10, s_i64_11, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_10 = __t38;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, s_i32_7, s_i32_8, s_i32_9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 40u32)?;
    s_i64_1 = 0i64;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 27usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t39 = __call_res?;
    s_i32_0 = __t39;
    l32 = s_i32_0;
    s_i32_0 = l0;
    s_i32_1 = l1;
    s_i32_2 = l2;
    s_i32_3 = l3;
    s_i32_3 = ops::i32_load(vm, 0, s_i32_3, 4u32)?;
    s_i32_4 = l3;
    s_i32_4 = ops::i32_load(vm, 0, s_i32_4, 8u32)?;
    s_i32_5 = l4;
    s_i32_6 = l5;
    s_i32_7 = l6;
    s_i32_8 = l7;
    s_i32_9 = l8;
    s_i32_10 = l9;
    s_i32_11 = l32;
    s_i32_12 = l32;
    s_i32_12 = ops::i32_load(vm, 0, s_i32_12, 12u32)?;
    let __t40 = s_i32_0;
    let __t41 = s_i32_1;
    let __t42 = s_i32_2;
    let __t43 = s_i32_3;
    let __t44 = s_i32_4;
    let __t45 = s_i32_5;
    let __t46 = s_i32_6;
    let __t47 = s_i32_7;
    let __t48 = s_i32_8;
    let __t49 = s_i32_9;
    let __t50 = s_i32_10;
    let __t51 = s_i32_11;
    let __t52 = s_i32_12;
    return SubstituteInstance::tail_dispatch_void(vm, TailStep_void::Tail(TailTarget_void::Func314(__t40, __t41, __t42, __t43, __t44, __t45, __t46, __t47, __t48, __t49, __t50, __t51, __t52)), host);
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
        let res = DISPATCH.call_direct_p_unit_ret_i32(vm, 3usize, host);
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

