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

//! Generated native Rust WebAssembly substitute chunk `85900_15192_5`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_aed6b813b954_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut l16: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
            l16 = ops::i64_add(l16, 1i64);
        } else {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l16, host)?;
            l16 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 16u32)?;
            l19 = s_i32_0;
            s_i32_0 = l19;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                    l20 = s_i32_0;
                    s_i32_0 = l20;
                } else {
                    l21 = 12i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l22 = s_i32_2;
                    ops::i32_store(vm, 0, l22, 0u32, l21)?;
                    let __t0 = l0;
                    let __t1 = l16;
                    let __t2 = l22;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                }
            }
        }
    }
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l24, s_i32_1, l23, host)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l16, 1i64), host)?;
    let __t3 = s_i32_0;
    let __t4 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_aed6b813b954(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aed6b813b954_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_65aa5da0f5aa_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l7 = s_i32_0;
            s_i32_0 = l7;
        } else {
            l8 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l9 = s_i32_2;
            ops::i32_store(vm, 0, l9, 0u32, l8)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l9;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
        }
    }
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l5, 1i64), host)?;
    l11 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 26i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l13 = s_i32_0;
    'blk_3: {
        if l13 != 0 {
            l11 = ops::i64_add(l11, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l14 = s_i32_0;
    l15 = 1i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l15) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    'blk_7: {
                        if l13 != 0 {
                            l17 = 15i32;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l18 = s_i32_2;
                            ops::i32_store(vm, 0, l18, 0u32, l17)?;
                            let __t3 = l0;
                            let __t4 = l11;
                            let __t5 = l18;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t3, __t4, __t5);
                        } else {
                            l15 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 27i32) != 0 {
                            'blk_9: {
                                if l13 != 0 {
                                    l11 = ops::i64_add(l11, 1i64);
                                    l15 = 0i32;
                                } else {
                                    l19 = 11i32;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i32_store(vm, 0, l20, 0u32, l19)?;
                                    let __t6 = l0;
                                    let __t7 = l11;
                                    let __t8 = l20;
                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t6, __t7, __t8);
                                }
                            }
                        } else {
                            'blk_10: {
                                if ops::i32_eqz(l13) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l11, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 1i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l15 = 0i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l11, l4, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                                            l22 = s_i32_0;
                                            l23 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l24 = s_i32_0;
                                            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                                            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                                            l25 = l24;
                                            l26 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l27 = s_i32_0;
                                            ops::i32_store(vm, 0, l27, 0u32, l25)?;
                                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                                            l28 = l27;
                                            l29 = l22;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l30 = s_i32_0;
                                            ops::i32_store(vm, 0, l30, 0u32, l23)?;
                                            ops::i32_store(vm, 0, l30, 4u32, l28)?;
                                            ops::i32_store(vm, 0, l30, 8u32, l29)?;
                                            l31 = l30;
                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                            l32 = s_i32_0;
                                            s_i32_0 = l32;
                                        }
                                    }
                                    l33 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l14, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
                                    l11 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l2, l3, l10, s_i32_3, host)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l0, l11, host)?;
    let __t9 = s_i32_0;
    let __t10 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_65aa5da0f5aa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_65aa5da0f5aa_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_54a9bd319ca0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_2;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l6;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        }
    }
    l7 = s_i32_0;
    l8 = ops::i64_add(l1, 1i64);
    l10 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l13 = s_i32_0;
    ops::i32_store8(vm, 0, l13, 0u32, l10)?;
    ops::i32_store(vm, 0, l13, 4u32, l12)?;
    l9 = l13;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l8, 1i64), l2, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                    l16 = s_i32_0;
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    l23 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l17)?;
                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                }
            }
            l27 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l28 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 23i32) != 0 {
                    l30 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    l9 = l32;
                    l8 = ops::i64_add(l28, 1i64);
                } else {
                    l33 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l34 = s_i32_2;
                    ops::i32_store(vm, 0, l34, 0u32, l33)?;
                    let __t3 = l0;
                    let __t4 = l28;
                    let __t5 = l34;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t3, __t4, __t5);
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l8, host)?;
    l35 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l35, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 29i32) != 0 {
            l35 = ops::i64_add(l35, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l37, l9, l7, host)?;
    let __t6 = s_i32_0;
    let __t7 = l35;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_54a9bd319ca0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_54a9bd319ca0_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_22002f3117c6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l16, 1i64), host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = l19;
                } else {
                    l20 = 12i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l21 = s_i32_2;
                    ops::i32_store(vm, 0, l21, 0u32, l20)?;
                    let __t0 = l0;
                    let __t1 = l1;
                    let __t2 = l21;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
                }
            }
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
            l25 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l26 = s_i32_1;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l23, l26, l22, host)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l16, 2i64), host)?;
            let __t3 = s_i32_0;
            let __t4 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
            l28 = s_i32_0;
            s_i32_0 = l28;
        } else {
            l29 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l30 = s_i32_2;
            ops::i32_store(vm, 0, l30, 0u32, l29)?;
            let __t5 = l0;
            let __t6 = l1;
            let __t7 = l30;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t5, __t6, __t7);
        }
    }
    l31 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_1;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l35 = l34;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l36 = s_i32_1;
    ops::i32_store8(vm, 0, l36, 0u32, l33)?;
    ops::i32_store(vm, 0, l36, 4u32, l35)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l32, l36, l31, host)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 1i64), host)?;
    let __t8 = s_i32_0;
    let __t9 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_22002f3117c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_22002f3117c6_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f4b3862b9c7d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l7 = s_i32_0;
            s_i32_0 = l7;
        } else {
            l8 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l9 = s_i32_2;
            ops::i32_store(vm, 0, l9, 0u32, l8)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l9;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
        }
    }
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l5, 1i64), host)?;
    l11 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 26i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l13 = s_i32_0;
    'blk_3: {
        if l13 != 0 {
            l11 = ops::i64_add(l11, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l14 = s_i32_0;
    l15 = 1i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l15) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    'blk_7: {
                        if l13 != 0 {
                            l17 = 15i32;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l18 = s_i32_2;
                            ops::i32_store(vm, 0, l18, 0u32, l17)?;
                            let __t3 = l0;
                            let __t4 = l11;
                            let __t5 = l18;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t3, __t4, __t5);
                        } else {
                            l15 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 27i32) != 0 {
                            'blk_9: {
                                if l13 != 0 {
                                    l11 = ops::i64_add(l11, 1i64);
                                    l15 = 0i32;
                                } else {
                                    l19 = 11i32;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i32_store(vm, 0, l20, 0u32, l19)?;
                                    let __t6 = l0;
                                    let __t7 = l11;
                                    let __t8 = l20;
                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t6, __t7, __t8);
                                }
                            }
                        } else {
                            'blk_10: {
                                if ops::i32_eqz(l13) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l11, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 1i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l15 = 0i32;
                                } else {
                                    'blk_12: {
                                        if l13 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l11, l4, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l11, l4, host)?;
                                        }
                                    }
                                    l21 = s_i32_0;
                                    l22 = l21;
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                                    'blk_13: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                                            l23 = s_i32_0;
                                            l24 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l25 = s_i32_0;
                                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                            l26 = l25;
                                            l27 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l28 = s_i32_0;
                                            ops::i32_store(vm, 0, l28, 0u32, l26)?;
                                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                                            l29 = l28;
                                            l30 = l23;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l31 = s_i32_0;
                                            ops::i32_store(vm, 0, l31, 0u32, l24)?;
                                            ops::i32_store(vm, 0, l31, 4u32, l29)?;
                                            ops::i32_store(vm, 0, l31, 8u32, l30)?;
                                            l32 = l31;
                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                            l33 = s_i32_0;
                                            s_i32_0 = l33;
                                        }
                                    }
                                    l34 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l34, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l34, 8u32)?;
                                    l11 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l2, l3, l10, s_i32_3, host)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, l11, host)?;
    let __t9 = s_i32_0;
    let __t10 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_f4b3862b9c7d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f4b3862b9c7d_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c7ab6412a9d1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l52: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l7 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l8, 16u32, 112i32)?;
            ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l8, 18u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l10 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 102i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    let __t0 = l0;
                    let __t1 = l4;
                    let __t2 = l2;
                    let __t3 = l5;
                    let __t4 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2, __t3, __t4);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l12, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, 37i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l14 = s_i32_0;
            'blk_7: {
                if l14 != 0 {
                    let __t5 = l0;
                    let __t6 = l4;
                    let __t7 = l2;
                    let __t8 = l5;
                    let __t9 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 6usize, __t5, __t6, __t7, __t8, __t9);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l15, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l15, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l15, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l15, 20u32, 99i32)?;
            ops::i32_store8(vm, 0, l15, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l15, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    let __t10 = l0;
                    let __t11 = l4;
                    let __t12 = l2;
                    let __t13 = l5;
                    let __t14 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 7usize, __t10, __t11, __t12, __t13, __t14);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l16, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l16, 17u32, 110i32)?;
            ops::i32_store8(vm, 0, l16, 18u32, 117i32)?;
            ops::i32_store8(vm, 0, l16, 19u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l16, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    let __t15 = l0;
                    let __t16 = l4;
                    let __t17 = l2;
                    let __t18 = l5;
                    let __t19 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 8usize, __t15, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l17, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l17, 17u32, 114i32)?;
            ops::i32_store8(vm, 0, l17, 18u32, 97i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l17, 19u32, 110i32)?;
            ops::i32_store8(vm, 0, l17, 20u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l17, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    let __t20 = l0;
                    let __t21 = l4;
                    let __t22 = l2;
                    let __t23 = l5;
                    let __t24 = 0i32;
                    let __t25 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t20, __t21, __t22, __t23, __t24, __t25);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l18, 16u32, 111i32)?;
            ops::i32_store8(vm, 0, l18, 17u32, 112i32)?;
            ops::i32_store8(vm, 0, l18, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l18, 19u32, 113i32)?;
            ops::i32_store8(vm, 0, l18, 20u32, 117i32)?;
            ops::i32_store8(vm, 0, l18, 21u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l18, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l19, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l19, 17u32, 121i32)?;
                    ops::i32_store8(vm, 0, l19, 18u32, 112i32)?;
                    ops::i32_store8(vm, 0, l19, 19u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l19, host)?;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    let __t26 = l0;
                    let __t27 = l4;
                    let __t28 = l2;
                    let __t29 = l5;
                    let __t30 = 1i32;
                    let __t31 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t26, __t27, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l20, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l20, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l20, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l20, 19u32, 115i32)?;
            ops::i32_store8(vm, 0, l20, 20u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l20, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, l4, 1i32, l5, l3, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    'blk_14: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                            l22 = s_i32_0;
                            l23 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                            l25 = l24;
                            l26 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = l22;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, l23)?;
                            ops::i32_store(vm, 0, l30, 4u32, l28)?;
                            ops::i32_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                            l32 = s_i32_0;
                            s_i32_0 = l32;
                        }
                    }
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
                    let __t32 = s_i32_0;
                    let __t33 = s_i64_1;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t32, __t33);
                } else {
                }
            }
            'blk_15: {
                if l5 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, ops::i64_sub(l4, 1i64), 1i32, 1i32, l3, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    'blk_16: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                            l35 = s_i32_0;
                            l36 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                            l38 = l37;
                            l39 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, l38)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            l42 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, l36)?;
                            ops::i32_store(vm, 0, l43, 4u32, l41)?;
                            ops::i32_store(vm, 0, l43, 8u32, l42)?;
                            l44 = l43;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = l45;
                        }
                    }
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l46, 8u32)?;
                    let __t34 = s_i32_0;
                    let __t35 = s_i64_1;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t34, __t35);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, l4, l3, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    'blk_17: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
            l48 = s_i32_0;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            l52 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            l55 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l49)?;
            ops::i32_store(vm, 0, l56, 4u32, l54)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l58 = s_i32_0;
            s_i32_0 = l58;
        }
    }
    l59 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
    vm.deduct_1(host)?;
    s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
    let __t36 = s_i32_0;
    let __t37 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t36, __t37);
    }

    #[inline(never)]
    pub fn f_c7ab6412a9d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c7ab6412a9d1_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_70bc08c2fd7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l70: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l3 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l8 = s_i32_0;
    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
    ops::i32_store(vm, 0, l8, 4u32, l7)?;
    l4 = l8;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l11 = l12;
    l13 = 0i32;
    l14 = 1i32;
    l15 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l15)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l15 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 3i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                            l17 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l13 = ops::i32_add(l13, 1i32);
                                    'blk_6: {
                                        if ops::i32_gt_u(l13, 1i32) != 0 {
                                            'blk_7: {
                                                if l14 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l11, host)?;
                                                } else {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l11, host)?;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l18 = s_i32_0;
                                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                            l11 = l18;
                                        } else {
                                        }
                                    }
                                    l2 = ops::i64_add(l2, 1i64);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                                    'blk_8: {
                                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                                            l19 = s_i32_0;
                                            l13 = 0i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 2u32)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
                                                } else {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                                                    l20 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                                    l21 = s_i32_1;
                                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                                    ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l21, 16u32, l20)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l11, l21, host)?;
                                                    l11 = s_i32_0;
                                                }
                                            }
                                            l2 = ops::i64_add(l2, 1i64);
                                        } else {
                                            l13 = 0i32;
                                            l22 = l11;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l23 = s_i32_0;
                                            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                            l11 = l23;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                                            l24 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                                            'blk_10: {
                                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                                                    l25 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
                                                    l26 = s_i32_1;
                                                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                                    ops::i32_store(vm, 0, l26, 4u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l26, 8u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l26, 16u32, 110i32)?;
                                                    ops::i32_store8(vm, 0, l26, 17u32, 115i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l25, l26, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l27 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                            'blk_11: {
                                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                                                    l29 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                                                    l30 = s_i32_1;
                                                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                                    ops::i32_store(vm, 0, l30, 4u32, 3i32)?;
                                                    ops::i32_store(vm, 0, l30, 8u32, 3i32)?;
                                                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l30, 16u32, 117i32)?;
                                                    ops::i32_store8(vm, 0, l30, 17u32, 115i32)?;
                                                    ops::i32_store8(vm, 0, l30, 18u32, 101i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l29, l30, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l31 = s_i32_0;
                                            'blk_12: {
                                                if l14 != 0 {
                                                    s_i32_0 = l27;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l22, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l2, 1i64), host)?;
                                                    l32 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                    'blk_14: {
                                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                            l33 = s_i32_0;
                                                            l34 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                            l35 = s_i32_0;
                                                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                                            l36 = l35;
                                                            l37 = l33;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                                            l38 = s_i32_0;
                                                            ops::i32_store(vm, 0, l38, 0u32, l34)?;
                                                            ops::i32_store(vm, 0, l38, 4u32, l36)?;
                                                            ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                                            l39 = l38;
                                                            return Ok(l39);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                                                            l40 = s_i32_0;
                                                            s_i32_0 = l40;
                                                        }
                                                    }
                                                    l41 = s_i32_0;
                                                    l42 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                                    l43 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                                    l4 = l44;
                                                    s_i64_1 = ops::i64_load(vm, 0, l41, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, s_i64_1, host)?;
                                                    l2 = s_i64_0;
                                                } else {
                                                    'blk_15: {
                                                        if l14 != 0 {
                                                            s_i32_0 = l31;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l0, l2, l22, host)?;
                                                            l45 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                            'blk_17: {
                                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                                    l46 = s_i32_0;
                                                                    l47 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                                    l48 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                                                    l49 = l48;
                                                                    l50 = l46;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                                                    l51 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l51, 0u32, l47)?;
                                                                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                                                                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                                                                    l52 = l51;
                                                                    return Ok(l52);
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                                                    l53 = s_i32_0;
                                                                    s_i32_0 = l53;
                                                                }
                                                            }
                                                            l54 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l54, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, s_i32_1, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l54, 8u32)?;
                                                            l2 = s_i64_0;
                                                        } else {
                                                            l14 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l0, l2, l22, l1, host)?;
                                                            l55 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                                                            'blk_18: {
                                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                                                                    l56 = s_i32_0;
                                                                    l57 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                                                    l58 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                                                    l59 = l58;
                                                                    l60 = l56;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                                                    l61 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l61, 0u32, l57)?;
                                                                    ops::i32_store(vm, 0, l61, 4u32, l59)?;
                                                                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                                                                    l62 = l61;
                                                                    return Ok(l62);
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                                                    l63 = s_i32_0;
                                                                    s_i32_0 = l63;
                                                                }
                                                            }
                                                            l64 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l64, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
                                                            l2 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l11, host)?;
    l65 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l9, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l4, s_i32_2, s_i32_3, host)?;
    l66 = s_i32_0;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, l67)?;
    l69 = l68;
    l70 = 0i64;
    l71 = 0i64;
    l72 = 0i32;
    l73 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l70)?;
    ops::i64_store(vm, 0, l74, 8u32, l71)?;
    ops::i32_store(vm, 0, l74, 16u32, l72)?;
    ops::i32_store(vm, 0, l74, 20u32, l73)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, l69)?;
    ops::i32_store(vm, 0, l78, 4u32, l75)?;
    ops::i32_store(vm, 0, l78, 8u32, l77)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l65)?;
    ops::i32_store(vm, 0, l80, 4u32, l66)?;
    ops::i32_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_50b130cdfbc3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l8 = s_i32_0;
            let __t0 = l8;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l9 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
    }

    #[inline(never)]
    pub fn f_50b130cdfbc3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_50b130cdfbc3_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_85eae97d8848(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = 0i32;
    l5 = l0;
    l6 = l1;
    l7 = l2;
    l8 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, l5)?;
    ops::i32_store(vm, 0, l9, 4u32, l6)?;
    ops::i32_store(vm, 0, l9, 8u32, l7)?;
    ops::i64_store(vm, 0, l9, 16u32, l8)?;
    l10 = l9;
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, l11)?;
    l13 = l12;
    l14 = 0i64;
    l15 = 0i64;
    l16 = 0i32;
    l17 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l14)?;
    ops::i64_store(vm, 0, l18, 8u32, l15)?;
    ops::i32_store(vm, 0, l18, 16u32, l16)?;
    ops::i32_store(vm, 0, l18, 20u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, l13)?;
    ops::i32_store(vm, 0, l22, 4u32, l19)?;
    ops::i32_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l4)?;
    ops::i32_store(vm, 0, l24, 4u32, l10)?;
    ops::i32_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_47655b4efe6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, l7)?;
    ops::i32_store(vm, 0, l14, 4u32, l9)?;
    ops::i32_store(vm, 0, l14, 8u32, l11)?;
    ops::i32_store(vm, 0, l14, 12u32, l13)?;
    l15 = l14;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, l3)?;
    ops::i32_store(vm, 0, l17, 4u32, l5)?;
    ops::i32_store(vm, 0, l17, 8u32, l15)?;
    ops::i64_store(vm, 0, l17, 16u32, l16)?;
    l18 = l17;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l1)?;
    ops::i32_store(vm, 0, l20, 4u32, l18)?;
    ops::i32_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_8c789c56c939(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = ops::i64_add(l1, 1i64);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, l2) != 0 {
                    l6 = ops::i64_add(l4, 1i64);
                    l7 = l0;
                    l8 = l1;
                    l9 = l6;
                    'blk_4: {
                        if ops::i64_le_u(l8, l9) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l9, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l10 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l7, l8, l9, host)?;
                            l11 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                            ops::i32_store(vm, 0, l12, 4u32, l11)?;
                            s_i32_0 = l12;
                        } else {
                            l13 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            l15 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                            ops::i32_store(vm, 0, l16, 4u32, l15)?;
                            s_i32_0 = l16;
                        }
                    }
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = l18;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                            s_i32_0 = l19;
                        }
                    }
                    l20 = s_i32_0;
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    l24 = l20;
                    l25 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, l23)?;
                    ops::i32_store(vm, 0, l26, 4u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l21)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    l29 = l28;
                    return Ok(l29);
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            l4 = ops::i64_add(l4, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                            l4 = ops::i64_add(l4, 3i64);
                                        } else {
                                            l4 = ops::i64_add(l4, 2i64);
                                        }
                                    }
                                } else {
                                    l4 = ops::i64_add(l4, 1i64);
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
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    l34 = l33;
    l35 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l32)?;
    ops::i32_store(vm, 0, l36, 4u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l38 = s_i32_0;
    ops::i32_store8(vm, 0, l38, 0u32, l30)?;
    ops::i32_store(vm, 0, l38, 4u32, l37)?;
    l39 = l38;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_448ba16afdcb_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
            l6 = s_i32_0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l13)?;
            ops::i32_store(vm, 0, l20, 4u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l9)?;
            ops::i32_store(vm, 0, l23, 4u32, l11)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i64_store(vm, 0, l23, 16u32, l22)?;
            l24 = l23;
            l25 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l7)?;
            ops::i32_store(vm, 0, l26, 4u32, l24)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l28 = s_i32_0;
            s_i32_0 = l28;
        }
    }
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    l31 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            l32 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l32, s_i32_1, host)?;
        } else {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            s_i32_0 = l36;
        }
    }
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
        } else {
            l38 = l37;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    l39 = s_i32_0;
                    l30 = l39;
                } else {
                }
            }
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
    l40 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l41 = s_i32_0;
    l42 = 1i32;
    l43 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l43)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l40, host)?;
            l44 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
            l40 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_ge_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l45 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l45)?;
                    let __t0 = l46;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l40, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_9: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l41, s_i32_1, host)?;
                        } else {
                        }
                    }
                    l40 = ops::i64_add(l40, 1i64);
                    l43 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_10: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l41, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l47 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            s_i32_0 = l50;
                        } else {
                            l51 = 1i32;
                            l52 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                            ops::i32_store(vm, 0, l53, 4u32, l52)?;
                            s_i32_0 = l53;
                        }
                    }
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, l40, l2, l54, l4, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    'blk_12: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                            l56 = s_i32_0;
                            l57 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            l59 = l58;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            l61 = l60;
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
                            ops::i32_store(vm, 0, l70, 0u32, l63)?;
                            ops::i32_store(vm, 0, l70, 4u32, l65)?;
                            ops::i32_store(vm, 0, l70, 8u32, l67)?;
                            ops::i32_store(vm, 0, l70, 12u32, l69)?;
                            l71 = l70;
                            l72 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, l59)?;
                            ops::i32_store(vm, 0, l73, 4u32, l61)?;
                            ops::i32_store(vm, 0, l73, 8u32, l71)?;
                            ops::i64_store(vm, 0, l73, 16u32, l72)?;
                            l74 = l73;
                            l75 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store(vm, 0, l76, 0u32, l57)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l76, 4u32, l74)?;
                            ops::i32_store(vm, 0, l76, 8u32, l75)?;
                            l77 = l76;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l77));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                            l78 = s_i32_0;
                            s_i32_0 = l78;
                        }
                    }
                    l79 = s_i32_0;
                    'blk_13: {
                        if l42 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                            l30 = s_i32_0;
                        } else {
                        }
                    }
                    l42 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l79, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l41, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l79, 16u32)?;
                    l40 = s_i64_0;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l80 = 17i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            vm.deduct_1(host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l80)?;
            let __t1 = l81;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t1);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l82 = s_i32_0;
    vm.deduct_1(host)?;
    l83 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
    l84 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l86, 16u32, l82)?;
    ops::i32_store(vm, 0, l86, 20u32, l83)?;
    ops::i32_store(vm, 0, l86, 24u32, l84)?;
    ops::i32_store(vm, 0, l86, 28u32, l85)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l86, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, l30, host)?;
    let __t2 = s_i32_0;
    let __t3 = s_i32_1;
    let __t4 = l2;
    let __t5 = l40;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 16usize, __t2, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_448ba16afdcb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_448ba16afdcb_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f405c62b31e0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    l5 = ops::i32_eq(l1, s_i32_1);
    l6 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l7 = l8;
    'blk_1: {
        if l5 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l10 = 11i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l10)?;
                    let __t0 = l11;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    l7 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                    l6 = s_i64_0;
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l14 = s_i32_0;
            l15 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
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
            ops::i32_store(vm, 0, l28, 0u32, l21)?;
            ops::i32_store(vm, 0, l28, 4u32, l23)?;
            ops::i32_store(vm, 0, l28, 8u32, l25)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l17)?;
            ops::i32_store(vm, 0, l31, 4u32, l19)?;
            ops::i32_store(vm, 0, l31, 8u32, l29)?;
            ops::i64_store(vm, 0, l31, 16u32, l30)?;
            l32 = l31;
            l33 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l15)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = l36;
        }
    }
    l37 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l39 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l39)?;
            let __t1 = l40;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l41 = s_i32_0;
            s_i32_0 = l41;
        }
    }
    l42 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_1, host)?;
    l6 = s_i64_0;
    vm.deduct_1(host)?;
    'blk_5: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l43 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l43)?;
                    let __t2 = l44;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t2);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l37, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, s_i32_2, host)?;
            l45 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l48 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l50, 16u32, l46)?;
            ops::i32_store(vm, 0, l50, 20u32, l47)?;
            ops::i32_store(vm, 0, l50, 24u32, l48)?;
            ops::i32_store(vm, 0, l50, 28u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l50, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            let __t3 = s_i32_0;
            let __t4 = s_i32_1;
            let __t5 = l45;
            let __t6 = ops::i64_add(l6, 1i64);
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t3, __t4, __t5, __t6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l54 = s_i32_0;
            ops::i32_store8(vm, 0, l54, 0u32, l51)?;
            ops::i32_store(vm, 0, l54, 4u32, l53)?;
            s_i32_0 = l54;
        } else {
            l55 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l57 = s_i32_0;
            ops::i32_store8(vm, 0, l57, 0u32, l55)?;
            ops::i32_store(vm, 0, l57, 4u32, l56)?;
            s_i32_0 = l57;
        }
    }
    l58 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l6, l3, l58, l4, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
            l60 = s_i32_0;
            l61 = 1i32;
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
            ops::i32_store(vm, 0, l74, 0u32, l67)?;
            ops::i32_store(vm, 0, l74, 4u32, l69)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l74, 8u32, l71)?;
            ops::i32_store(vm, 0, l74, 12u32, l73)?;
            l75 = l74;
            l76 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, l63)?;
            ops::i32_store(vm, 0, l77, 4u32, l65)?;
            ops::i32_store(vm, 0, l77, 8u32, l75)?;
            ops::i64_store(vm, 0, l77, 16u32, l76)?;
            l78 = l77;
            l79 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, l61)?;
            ops::i32_store(vm, 0, l80, 4u32, l78)?;
            ops::i32_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l81));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l82 = s_i32_0;
            s_i32_0 = l82;
        }
    }
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
        }
    }
    l84 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l84, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l85 = 17i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l85)?;
            let __t7 = l86;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t7);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l84, host)?;
    l87 = s_i32_0;
    'blk_12: {
        if l5 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
        }
    }
    l88 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l88, host)?;
    l89 = s_i32_0;
    l90 = l7;
    l91 = l84;
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l92 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
    l93 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l94, 16u32, l89)?;
    ops::i32_store(vm, 0, l94, 20u32, l90)?;
    ops::i32_store(vm, 0, l94, 24u32, l91)?;
    ops::i32_store(vm, 0, l94, 28u32, l92)?;
    ops::i32_store(vm, 0, l94, 32u32, l93)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l94, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l83, 16u32)?;
    let __t8 = s_i32_0;
    let __t9 = s_i32_1;
    let __t10 = l87;
    let __t11 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t8, __t9, __t10, __t11);
    }

    #[inline(never)]
    pub fn f_f405c62b31e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f405c62b31e0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e4ccdbe2b632_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l5 = s_i32_0;
    l7 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l10 = s_i32_0;
    ops::i32_store8(vm, 0, l10, 0u32, l7)?;
    ops::i32_store(vm, 0, l10, 4u32, l9)?;
    l6 = l10;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l4, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l4 = ops::i64_add(l4, 1i64);
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    l12 = s_i32_0;
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, l19)?;
                    ops::i32_store(vm, 0, l26, 4u32, l21)?;
                    ops::i32_store(vm, 0, l26, 8u32, l23)?;
                    ops::i32_store(vm, 0, l26, 12u32, l25)?;
                    l27 = l26;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l15)?;
                    ops::i32_store(vm, 0, l29, 4u32, l17)?;
                    ops::i32_store(vm, 0, l29, 8u32, l27)?;
                    ops::i64_store(vm, 0, l29, 16u32, l28)?;
                    l30 = l29;
                    l31 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l13)?;
                    ops::i32_store(vm, 0, l32, 4u32, l30)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l36 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l36)?;
                    let __t0 = l37;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
            l5 = s_i32_0;
            l38 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l40 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l6 = l40;
            s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
            l4 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l42 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l42)?;
            let __t1 = l43;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t1);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
            l44 = s_i32_0;
            s_i32_0 = l44;
        }
    }
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l45, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, host)?;
            l6 = s_i32_0;
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l45, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i64_1, l2, l6, l3, host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
            l47 = s_i32_0;
            l48 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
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
            ops::i32_store(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l56)?;
            ops::i32_store(vm, 0, l61, 8u32, l58)?;
            ops::i32_store(vm, 0, l61, 12u32, l60)?;
            l62 = l61;
            l63 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l50)?;
            ops::i32_store(vm, 0, l64, 4u32, l52)?;
            ops::i32_store(vm, 0, l64, 8u32, l62)?;
            ops::i64_store(vm, 0, l64, 16u32, l63)?;
            l65 = l64;
            l66 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l48)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l67, 4u32, l65)?;
            ops::i32_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l68));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l69 = s_i32_0;
            s_i32_0 = l69;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l71 = s_i32_0;
    l72 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l75, 16u32, l71)?;
    ops::i32_store(vm, 0, l75, 20u32, l72)?;
    ops::i32_store(vm, 0, l75, 24u32, l73)?;
    ops::i32_store(vm, 0, l75, 28u32, l74)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l75, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l70, 16u32)?;
    let __t2 = s_i32_0;
    let __t3 = s_i32_1;
    let __t4 = l2;
    let __t5 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t2, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_e4ccdbe2b632(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e4ccdbe2b632_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0a5c53b871d8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l11)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l9, host)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l9 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l13)?;
                    let __t1 = l14;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l9, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_6: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
                        } else {
                        }
                    }
                    l9 = ops::i64_add(l9, 1i64);
                    l11 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_7: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
                        } else {
                        }
                    }
                    l15 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_3;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l18 = s_i32_3;
                    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, l9, l2, l18, l3, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                            l20 = s_i32_0;
                            l21 = 1i32;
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
                            ops::i32_store(vm, 0, l34, 0u32, l27)?;
                            ops::i32_store(vm, 0, l34, 4u32, l29)?;
                            ops::i32_store(vm, 0, l34, 8u32, l31)?;
                            ops::i32_store(vm, 0, l34, 12u32, l33)?;
                            l35 = l34;
                            l36 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, l23)?;
                            ops::i32_store(vm, 0, l37, 4u32, l25)?;
                            ops::i32_store(vm, 0, l37, 8u32, l35)?;
                            ops::i64_store(vm, 0, l37, 16u32, l36)?;
                            l38 = l37;
                            l39 = l20;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, l21)?;
                            ops::i32_store(vm, 0, l40, 4u32, l38)?;
                            ops::i32_store(vm, 0, l40, 8u32, l39)?;
                            vm.deduct_1(host)?;
                            l41 = l40;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l41));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l42 = s_i32_0;
                            s_i32_0 = l42;
                        }
                    }
                    l43 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 16u32)?;
                    l9 = s_i64_0;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l45 = s_i32_0;
            s_i32_0 = l45;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
        }
    }
    l46 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l49 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 16u32, l47)?;
    ops::i32_store(vm, 0, l51, 20u32, l48)?;
    ops::i32_store(vm, 0, l51, 24u32, l49)?;
    ops::i32_store(vm, 0, l51, 28u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l51, host)?;
    let __t2 = s_i32_0;
    let __t3 = l46;
    let __t4 = l2;
    let __t5 = l9;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 14usize, __t2, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_0a5c53b871d8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0a5c53b871d8_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d5478ad568c6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l1;
    l6 = l2;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = 0i64;
    l9 = 0i32;
    l10 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l11 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l12 = s_i32_0;
    l13 = 0i32;
    l14 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l14)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l5, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_3: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l9 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
            l5 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l16 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l16)?;
                    let __t0 = l17;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
            l18 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l18, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    l14 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i64_eq(l8, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l18, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l18, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l18, s_i32_1);
                                        }
                                    }
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l10 = 1i32;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l5, host)?;
                    l19 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, l19, l6, l3, l4, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                            l21 = s_i32_0;
                            l22 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                            l24 = l23;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            l26 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                            l28 = l27;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                            l30 = l29;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, l28)?;
                            ops::i32_store(vm, 0, l35, 4u32, l30)?;
                            ops::i32_store(vm, 0, l35, 8u32, l32)?;
                            ops::i32_store(vm, 0, l35, 12u32, l34)?;
                            l36 = l35;
                            l37 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, l24)?;
                            ops::i32_store(vm, 0, l38, 4u32, l26)?;
                            ops::i32_store(vm, 0, l38, 8u32, l36)?;
                            ops::i64_store(vm, 0, l38, 16u32, l37)?;
                            l39 = l38;
                            l40 = l21;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, l22)?;
                            ops::i32_store(vm, 0, l41, 4u32, l39)?;
                            ops::i32_store(vm, 0, l41, 8u32, l40)?;
                            vm.deduct_1(host)?;
                            l42 = l41;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = l43;
                        }
                    }
                    l44 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l44, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l12, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l13 = 1i32;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l6 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l44, 16u32)?;
                    l5 = s_i64_0;
                    l8 = ops::i64_add(l8, 1i64);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l7, host)?;
    l45 = s_i32_0;
    'blk_12: {
        if l13 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
        } else {
            s_i32_0 = l12;
        }
    }
    l46 = s_i32_0;
    'blk_13: {
        if ops::i64_eq(l8, 0i64) != 0 {
            s_i32_0 = ops::i32_eqz(l9);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            let __t1 = s_i32_0;
            let __t2 = s_i32_1;
            let __t3 = l2;
            let __t4 = l5;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 13usize, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    'blk_15: {
        if ops::i64_eq(l8, 1i64) != 0 {
            'blk_16: {
                if ops::i32_eqz(l9) != 0 {
                    s_i32_0 = ops::i32_eqz(l10);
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
            let __t5 = l11;
            let __t6 = l46;
            let __t7 = l2;
            let __t8 = l5;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 13usize, __t5, __t6, __t7, __t8);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l45, host)?;
    l48 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l50, 16u32, l47)?;
    ops::i32_store(vm, 0, l50, 20u32, l48)?;
    ops::i32_store(vm, 0, l50, 24u32, l49)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l50, host)?;
    let __t9 = s_i32_0;
    let __t10 = l46;
    let __t11 = l2;
    let __t12 = l5;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 13usize, __t9, __t10, __t11, __t12);
    }

    #[inline(never)]
    pub fn f_d5478ad568c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d5478ad568c6_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9061ad136048_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l12)?;
            ops::i32_store(vm, 0, l19, 4u32, l14)?;
            ops::i32_store(vm, 0, l19, 8u32, l16)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l8)?;
            ops::i32_store(vm, 0, l22, 4u32, l10)?;
            ops::i32_store(vm, 0, l22, 8u32, l20)?;
            ops::i64_store(vm, 0, l22, 16u32, l21)?;
            l23 = l22;
            l24 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l6)?;
            ops::i32_store(vm, 0, l25, 4u32, l23)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l27 = s_i32_0;
            s_i32_0 = l27;
        }
    }
    l28 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l30 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l30)?;
            let __t0 = l31;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l32 = s_i32_0;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
    l34 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_3;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l37 = s_i32_3;
    ops::i32_store8(vm, 0, l37, 0u32, l34)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l2, l37, l3, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l39 = s_i32_0;
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store(vm, 0, l53, 4u32, l48)?;
            ops::i32_store(vm, 0, l53, 8u32, l50)?;
            ops::i32_store(vm, 0, l53, 12u32, l52)?;
            l54 = l53;
            l55 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l42)?;
            ops::i32_store(vm, 0, l56, 4u32, l44)?;
            ops::i32_store(vm, 0, l56, 8u32, l54)?;
            ops::i64_store(vm, 0, l56, 16u32, l55)?;
            l57 = l56;
            l58 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l40)?;
            ops::i32_store(vm, 0, l59, 4u32, l57)?;
            ops::i32_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l61 = s_i32_0;
            s_i32_0 = l61;
        }
    }
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = l64;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                }
            }
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
        }
    }
    l65 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l65, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l66 = 17i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l66)?;
            let __t1 = l67;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, l65, host)?;
    l68 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l62, 16u32)?;
    l69 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l70 = s_i32_3;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l72 = s_i32_3;
    ops::i32_store8(vm, 0, l72, 0u32, l69)?;
    ops::i32_store(vm, 0, l72, 4u32, l71)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l68, l72, l3, host)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
    'blk_7: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
            l74 = s_i32_0;
            l75 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, l81)?;
            ops::i32_store(vm, 0, l88, 4u32, l83)?;
            ops::i32_store(vm, 0, l88, 8u32, l85)?;
            ops::i32_store(vm, 0, l88, 12u32, l87)?;
            l89 = l88;
            l90 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l77)?;
            ops::i32_store(vm, 0, l91, 4u32, l79)?;
            ops::i32_store(vm, 0, l91, 8u32, l89)?;
            ops::i64_store(vm, 0, l91, 16u32, l90)?;
            l92 = l91;
            l93 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l75)?;
            ops::i32_store(vm, 0, l94, 4u32, l92)?;
            ops::i32_store(vm, 0, l94, 8u32, l93)?;
            l95 = l94;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l95));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l96 = s_i32_0;
            s_i32_0 = l96;
        }
    }
    l97 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l98 = s_i32_0;
    l99 = l65;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    l100 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
    l101 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
    l102 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l103 = s_i32_0;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l103, 16u32, l98)?;
    ops::i32_store(vm, 0, l103, 20u32, l99)?;
    ops::i32_store(vm, 0, l103, 24u32, l100)?;
    ops::i32_store(vm, 0, l103, 28u32, l101)?;
    ops::i32_store(vm, 0, l103, 32u32, l102)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l103, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l97, 16u32)?;
    let __t2 = s_i32_0;
    let __t3 = s_i32_1;
    let __t4 = l2;
    let __t5 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 11usize, __t2, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_9061ad136048(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9061ad136048_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5dc88661dc03_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    l9 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l10 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l12)) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l10, host)?;
            l10 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l13)?;
                    let __t1 = l14;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l10, host)?;
            l15 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l15, s_i32_1) != 0 {
                    l10 = ops::i64_add(l10, 1i64);
                    l12 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l15, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, ops::i64_add(l10, 1i64), host)?;
                            l16 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l17 = 12i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store(vm, 0, l18, 0u32, l17)?;
                                    let __t2 = l18;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                                    l19 = s_i32_0;
                                    s_i32_0 = l19;
                                }
                            }
                            l20 = s_i32_0;
                            s_i32_2 = ops::i32_load(vm, 0, l20, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l2, l9, s_i32_2, host)?;
                            l21 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, s_i64_1, l2, l21, l3, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                                    l23 = s_i32_0;
                                    l24 = 1i32;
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
                                    ops::i32_store(vm, 0, l37, 0u32, l30)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l32)?;
                                    ops::i32_store(vm, 0, l37, 8u32, l34)?;
                                    ops::i32_store(vm, 0, l37, 12u32, l36)?;
                                    l38 = l37;
                                    l39 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l40, 4u32, l28)?;
                                    ops::i32_store(vm, 0, l40, 8u32, l38)?;
                                    ops::i64_store(vm, 0, l40, 16u32, l39)?;
                                    l41 = l40;
                                    l42 = l23;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, l24)?;
                                    ops::i32_store(vm, 0, l43, 4u32, l41)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                                    l44 = l43;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = l45;
                                }
                            }
                            l46 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            l47 = s_i32_1;
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                            l48 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                            l49 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l50 = s_i32_1;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l50, 16u32, l47)?;
                            ops::i32_store(vm, 0, l50, 20u32, l48)?;
                            ops::i32_store(vm, 0, l50, 24u32, l49)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l50, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l11, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l46, 16u32)?;
                            l10 = s_i64_0;
                        } else {
                            l51 = 11i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, l51)?;
                            let __t3 = l52;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l11, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l55 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l56 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l57, 16u32, l53)?;
    ops::i32_store(vm, 0, l57, 20u32, l54)?;
    ops::i32_store(vm, 0, l57, 24u32, l55)?;
    ops::i32_store(vm, 0, l57, 28u32, l56)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l57, host)?;
    let __t4 = s_i32_0;
    let __t5 = l9;
    let __t6 = l2;
    let __t7 = l10;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 16usize, __t4, __t5, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_5dc88661dc03(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5dc88661dc03_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5dce9d2a6e30_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l6)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l10 = s_i64_0;
    l11 = l2;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l13 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 16u32, l13)?;
    ops::i32_store(vm, 0, l15, 20u32, l14)?;
    l12 = l15;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l10, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, ops::i64_add(l10, 1i64), host)?;
            l10 = ops::i64_add(s_i64_0, 1i64);
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l10, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                    l17 = s_i32_0;
                    l18 = 1i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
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
                    ops::i32_store(vm, 0, l31, 0u32, l24)?;
                    ops::i32_store(vm, 0, l31, 4u32, l26)?;
                    ops::i32_store(vm, 0, l31, 8u32, l28)?;
                    ops::i32_store(vm, 0, l31, 12u32, l30)?;
                    l32 = l31;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, l20)?;
                    ops::i32_store(vm, 0, l34, 4u32, l22)?;
                    ops::i32_store(vm, 0, l34, 8u32, l32)?;
                    ops::i64_store(vm, 0, l34, 16u32, l33)?;
                    l35 = l34;
                    l36 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l18)?;
                    ops::i32_store(vm, 0, l37, 4u32, l35)?;
                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                }
            }
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l41 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l42 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l42, 0u32, l41)?;
                    let __t1 = l42;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l40, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l43 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l44 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l44)?;
                    let __t2 = l45;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l46 = s_i32_0;
                    s_i32_0 = l46;
                }
            }
            l47 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l40, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l2, s_i32_1, s_i32_2, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
            l10 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, l10, l11, l3, l4, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
            l49 = s_i32_0;
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l56)?;
            ops::i32_store(vm, 0, l63, 4u32, l58)?;
            ops::i32_store(vm, 0, l63, 8u32, l60)?;
            ops::i32_store(vm, 0, l63, 12u32, l62)?;
            l64 = l63;
            l65 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, l52)?;
            ops::i32_store(vm, 0, l66, 4u32, l54)?;
            ops::i32_store(vm, 0, l66, 8u32, l64)?;
            ops::i64_store(vm, 0, l66, 16u32, l65)?;
            l67 = l66;
            l68 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l50)?;
            ops::i32_store(vm, 0, l69, 4u32, l67)?;
            ops::i32_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            vm.deduct_1(host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l70));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l71 = s_i32_0;
            s_i32_0 = l71;
        }
    }
    l72 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l74 = s_i32_0;
    l75 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
    l76 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l77, 16u32, l73)?;
    ops::i32_store(vm, 0, l77, 20u32, l74)?;
    ops::i32_store(vm, 0, l77, 24u32, l75)?;
    ops::i32_store(vm, 0, l77, 28u32, l76)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l77, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l72, 4u32)?;
    s_i64_3 = ops::i64_load(vm, 0, l72, 16u32)?;
    let __t3 = s_i32_0;
    let __t4 = s_i32_1;
    let __t5 = l2;
    let __t6 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 13usize, __t3, __t4, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_5dce9d2a6e30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5dce9d2a6e30_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_280a7b33a30c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l26: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_3;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l8 = s_i32_3;
    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
    ops::i32_store(vm, 0, l8, 4u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l8, l4, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l10 = s_i32_0;
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store(vm, 0, l24, 4u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l21)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l13)?;
            ops::i32_store(vm, 0, l27, 4u32, l15)?;
            ops::i32_store(vm, 0, l27, 8u32, l25)?;
            ops::i64_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            l29 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l11)?;
            ops::i32_store(vm, 0, l30, 4u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l32 = s_i32_0;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
    l34 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l35 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l36 = s_i32_0;
    l37 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l37) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l34, host)?;
            l34 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l34, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l37 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l34, l2, l3, l4, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l39 = s_i32_0;
                            l40 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            l52 = l51;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l46)?;
                            ops::i32_store(vm, 0, l53, 4u32, l48)?;
                            ops::i32_store(vm, 0, l53, 8u32, l50)?;
                            ops::i32_store(vm, 0, l53, 12u32, l52)?;
                            l54 = l53;
                            l55 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, l42)?;
                            ops::i32_store(vm, 0, l56, 4u32, l44)?;
                            ops::i32_store(vm, 0, l56, 8u32, l54)?;
                            ops::i64_store(vm, 0, l56, 16u32, l55)?;
                            l57 = l56;
                            l58 = l39;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l40)?;
                            ops::i32_store(vm, 0, l59, 4u32, l57)?;
                            ops::i32_store(vm, 0, l59, 8u32, l58)?;
                            l60 = l59;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l61 = s_i32_0;
                            s_i32_0 = l61;
                        }
                    }
                    l62 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                            l36 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l62, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l35, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l62, 16u32)?;
                    l34 = s_i64_0;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l34, host)?;
    l34 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l63 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l34, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l34 = ops::i64_add(l34, 1i64);
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l34, l2, l3, l4, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                    l65 = s_i32_0;
                    l66 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, l72)?;
                    ops::i32_store(vm, 0, l79, 4u32, l74)?;
                    ops::i32_store(vm, 0, l79, 8u32, l76)?;
                    ops::i32_store(vm, 0, l79, 12u32, l78)?;
                    l80 = l79;
                    l81 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, l68)?;
                    ops::i32_store(vm, 0, l82, 4u32, l70)?;
                    ops::i32_store(vm, 0, l82, 8u32, l80)?;
                    ops::i64_store(vm, 0, l82, 16u32, l81)?;
                    l83 = l82;
                    l84 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, l66)?;
                    ops::i32_store(vm, 0, l85, 4u32, l83)?;
                    ops::i32_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                } else {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = l87;
                }
            }
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                    l36 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
            l63 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l88, 16u32)?;
            l34 = s_i64_0;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l34, host)?;
    l34 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l34, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    vm.deduct_1(host)?;
    'blk_10: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l89 = 15i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l89)?;
            let __t0 = l90;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l91 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l35, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l93 = s_i32_0;
    l94 = l63;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l95 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l96, 16u32, l91)?;
    ops::i32_store(vm, 0, l96, 20u32, l92)?;
    ops::i32_store(vm, 0, l96, 24u32, l93)?;
    ops::i32_store(vm, 0, l96, 28u32, l94)?;
    ops::i32_store(vm, 0, l96, 32u32, l95)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l96, host)?;
    let __t1 = s_i32_0;
    let __t2 = l36;
    let __t3 = l2;
    let __t4 = ops::i64_add(l34, 1i64);
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 14usize, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_280a7b33a30c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_280a7b33a30c_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6e87c76061d4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l150: i64 = 0i64;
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
    let mut l180: i64 = 0i64;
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
    let mut l241: i64 = 0i64;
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
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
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
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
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
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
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
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            let __t0 = l0;
            let __t1 = l2;
            let __t2 = l3;
            let __t3 = l5;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l6 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_3;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l9 = s_i32_3;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, l3, l9, l5, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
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
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l18)?;
                    ops::i32_store(vm, 0, l25, 4u32, l20)?;
                    ops::i32_store(vm, 0, l25, 8u32, l22)?;
                    ops::i32_store(vm, 0, l25, 12u32, l24)?;
                    l26 = l25;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l14)?;
                    ops::i32_store(vm, 0, l28, 4u32, l16)?;
                    ops::i32_store(vm, 0, l28, 8u32, l26)?;
                    ops::i64_store(vm, 0, l28, 16u32, l27)?;
                    l29 = l28;
                    l30 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l12)?;
                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                }
            }
            l34 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l34, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l36)?;
                    let __t4 = l37;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t4);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                }
            }
            l39 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_2 = ops::i32_load(vm, 0, l39, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, s_i32_1, s_i32_2, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                }
            }
            l42 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l46, 16u32, l43)?;
            ops::i32_store(vm, 0, l46, 20u32, l44)?;
            ops::i32_store(vm, 0, l46, 24u32, l45)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l46, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l39, 8u32)?;
            let __t5 = s_i32_0;
            let __t6 = l42;
            let __t7 = l3;
            let __t8 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t5, __t6, __t7, __t8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l47 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_3;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l50 = s_i32_3;
            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
            ops::i32_store(vm, 0, l50, 4u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, l3, l50, l5, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l52 = s_i32_0;
                    l53 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l59)?;
                    ops::i32_store(vm, 0, l66, 4u32, l61)?;
                    ops::i32_store(vm, 0, l66, 8u32, l63)?;
                    ops::i32_store(vm, 0, l66, 12u32, l65)?;
                    l67 = l66;
                    l68 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l55)?;
                    ops::i32_store(vm, 0, l69, 4u32, l57)?;
                    ops::i32_store(vm, 0, l69, 8u32, l67)?;
                    ops::i64_store(vm, 0, l69, 16u32, l68)?;
                    l70 = l69;
                    vm.deduct_1(host)?;
                    l71 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l53)?;
                    ops::i32_store(vm, 0, l72, 4u32, l70)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l73));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = l74;
                }
            }
            l75 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l75, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l77 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l77)?;
                    let __t9 = l78;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                    l79 = s_i32_0;
                    s_i32_0 = l79;
                }
            }
            l80 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l75, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l80, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, s_i32_1, s_i32_2, host)?;
            l81 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l80, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l3, l81, l5, host)?;
            l82 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l82, 8u32)?;
                    l83 = s_i32_0;
                    l84 = 1i32;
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
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    l96 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, l90)?;
                    ops::i32_store(vm, 0, l97, 4u32, l92)?;
                    ops::i32_store(vm, 0, l97, 8u32, l94)?;
                    ops::i32_store(vm, 0, l97, 12u32, l96)?;
                    l98 = l97;
                    l99 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, l86)?;
                    ops::i32_store(vm, 0, l100, 4u32, l88)?;
                    ops::i32_store(vm, 0, l100, 8u32, l98)?;
                    ops::i64_store(vm, 0, l100, 16u32, l99)?;
                    l101 = l100;
                    l102 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l84)?;
                    ops::i32_store(vm, 0, l103, 4u32, l101)?;
                    ops::i32_store(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l104));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = l105;
                }
            }
            l106 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
            l108 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
            l109 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l106, 0u32)?;
            l110 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l111, 16u32, l107)?;
            ops::i32_store(vm, 0, l111, 20u32, l108)?;
            ops::i32_store(vm, 0, l111, 24u32, l109)?;
            ops::i32_store(vm, 0, l111, 28u32, l110)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l111, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l75, 4u32)?;
            s_i64_3 = ops::i64_load(vm, 0, l106, 16u32)?;
            let __t10 = s_i32_0;
            let __t11 = s_i32_1;
            let __t12 = l3;
            let __t13 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t10, __t11, __t12, __t13);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l113 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, l113)?;
                    let __t14 = l114;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t14);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
                    l115 = s_i32_0;
                    s_i32_0 = l115;
                }
            }
            l116 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l116, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l117 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l118 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, l118)?;
                    let __t15 = l119;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t15);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                    l120 = s_i32_0;
                    s_i32_0 = l120;
                }
            }
            l121 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l121, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, s_i64_1, host)?;
            l122 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l116, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            l123 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l122, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    l124 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                    l125 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                    l126 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    l127 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l128, 16u32, l124)?;
                    ops::i32_store(vm, 0, l128, 20u32, l125)?;
                    ops::i32_store(vm, 0, l128, 24u32, l126)?;
                    ops::i32_store(vm, 0, l128, 28u32, l127)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l128, host)?;
                    let __t16 = s_i32_0;
                    let __t17 = l123;
                    let __t18 = l3;
                    let __t19 = ops::i64_add(l122, 1i64);
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            l129 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l130 = s_i32_3;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l132 = s_i32_3;
            ops::i32_store8(vm, 0, l132, 0u32, l129)?;
            ops::i32_store(vm, 0, l132, 4u32, l131)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l122, l3, l132, l5, host)?;
            l133 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l133, 8u32)?;
                    l134 = s_i32_0;
                    l135 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    l137 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    l139 = l138;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l140 = s_i32_0;
                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                    l141 = l140;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    l143 = l142;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l144 = s_i32_0;
                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                    ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                    l145 = l144;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    l147 = l146;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store(vm, 0, l148, 0u32, l141)?;
                    ops::i32_store(vm, 0, l148, 4u32, l143)?;
                    ops::i32_store(vm, 0, l148, 8u32, l145)?;
                    ops::i32_store(vm, 0, l148, 12u32, l147)?;
                    l149 = l148;
                    l150 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store(vm, 0, l151, 0u32, l137)?;
                    ops::i32_store(vm, 0, l151, 4u32, l139)?;
                    ops::i32_store(vm, 0, l151, 8u32, l149)?;
                    ops::i64_store(vm, 0, l151, 16u32, l150)?;
                    l152 = l151;
                    l153 = l134;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l154 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l154, 0u32, l135)?;
                    ops::i32_store(vm, 0, l154, 4u32, l152)?;
                    ops::i32_store(vm, 0, l154, 8u32, l153)?;
                    l155 = l154;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l155));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l133, 4u32)?;
                    l156 = s_i32_0;
                    s_i32_0 = l156;
                }
            }
            l157 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
            l159 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
            l160 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
            l161 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l162 = s_i32_0;
            ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
            ops::i32_store(vm, 0, l162, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l162, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l162, 16u32, l158)?;
            ops::i32_store(vm, 0, l162, 20u32, l159)?;
            ops::i32_store(vm, 0, l162, 24u32, l160)?;
            ops::i32_store(vm, 0, l162, 28u32, l161)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l162, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l157, 16u32)?;
            let __t20 = s_i32_0;
            let __t21 = l123;
            let __t22 = l3;
            let __t23 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t20, __t21, __t22, __t23);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l2, host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
            'blk_16: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 8u32)?;
                    l164 = s_i32_0;
                    l165 = 1i32;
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
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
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
                    ops::i32_store(vm, 0, l178, 0u32, l171)?;
                    ops::i32_store(vm, 0, l178, 4u32, l173)?;
                    ops::i32_store(vm, 0, l178, 8u32, l175)?;
                    ops::i32_store(vm, 0, l178, 12u32, l177)?;
                    l179 = l178;
                    l180 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l181 = s_i32_0;
                    ops::i32_store(vm, 0, l181, 0u32, l167)?;
                    ops::i32_store(vm, 0, l181, 4u32, l169)?;
                    ops::i32_store(vm, 0, l181, 8u32, l179)?;
                    ops::i64_store(vm, 0, l181, 16u32, l180)?;
                    l182 = l181;
                    l183 = l164;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l184 = s_i32_0;
                    ops::i32_store(vm, 0, l184, 0u32, l165)?;
                    ops::i32_store(vm, 0, l184, 4u32, l182)?;
                    ops::i32_store(vm, 0, l184, 8u32, l183)?;
                    l185 = l184;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l185));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
                    l186 = s_i32_0;
                    s_i32_0 = l186;
                }
            }
            l187 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 4u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l188 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l189 = s_i32_0;
                    ops::i32_store(vm, 0, l189, 0u32, l188)?;
                    let __t24 = l189;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t24);
                } else {
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l187, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_1, s_i32_2, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l187, 8u32)?;
            let __t25 = s_i32_0;
            let __t26 = s_i32_1;
            let __t27 = l3;
            let __t28 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t25, __t26, __t27, __t28);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_18: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_19: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l1, s_i32_1);
                }
            }
        }
    }
    vm.deduct_1(host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l2, host)?;
            l190 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l190, 0u32)?;
            'blk_21: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l190, 8u32)?;
                    l191 = s_i32_0;
                    l192 = 1i32;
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
                    ops::i32_store(vm, 0, l205, 0u32, l198)?;
                    ops::i32_store(vm, 0, l205, 4u32, l200)?;
                    ops::i32_store(vm, 0, l205, 8u32, l202)?;
                    ops::i32_store(vm, 0, l205, 12u32, l204)?;
                    l206 = l205;
                    l207 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l208 = s_i32_0;
                    ops::i32_store(vm, 0, l208, 0u32, l194)?;
                    ops::i32_store(vm, 0, l208, 4u32, l196)?;
                    ops::i32_store(vm, 0, l208, 8u32, l206)?;
                    ops::i64_store(vm, 0, l208, 16u32, l207)?;
                    l209 = l208;
                    l210 = l191;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l211 = s_i32_0;
                    ops::i32_store(vm, 0, l211, 0u32, l192)?;
                    ops::i32_store(vm, 0, l211, 4u32, l209)?;
                    ops::i32_store(vm, 0, l211, 8u32, l210)?;
                    l212 = l211;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l212));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l190, 4u32)?;
                    l213 = s_i32_0;
                    s_i32_0 = l213;
                }
            }
            l214 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l214, 4u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l215 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l216 = s_i32_0;
                    ops::i32_store(vm, 0, l216, 0u32, l215)?;
                    let __t29 = l216;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t29);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_23: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    l217 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    l218 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l219 = s_i32_0;
                    ops::i32_store8(vm, 0, l219, 0u32, l217)?;
                    ops::i32_store(vm, 0, l219, 4u32, l218)?;
                    s_i32_0 = l219;
                } else {
                    l220 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l214, 0u32)?;
                    l221 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l222 = s_i32_0;
                    ops::i32_store8(vm, 0, l222, 0u32, l220)?;
                    ops::i32_store(vm, 0, l222, 4u32, l221)?;
                    s_i32_0 = l222;
                }
            }
            l223 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l214, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l3, l223, l5, host)?;
            l224 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l224, 0u32)?;
            'blk_24: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l224, 8u32)?;
                    l225 = s_i32_0;
                    l226 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l227 = s_i32_0;
                    ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                    ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                    l228 = l227;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l229 = s_i32_0;
                    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                    l230 = l229;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l231 = s_i32_0;
                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                    l232 = l231;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l233 = s_i32_0;
                    ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
                    ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
                    l234 = l233;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l235 = s_i32_0;
                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                    l236 = l235;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l237 = s_i32_0;
                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                    ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                    l238 = l237;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l239 = s_i32_0;
                    ops::i32_store(vm, 0, l239, 0u32, l232)?;
                    ops::i32_store(vm, 0, l239, 4u32, l234)?;
                    ops::i32_store(vm, 0, l239, 8u32, l236)?;
                    ops::i32_store(vm, 0, l239, 12u32, l238)?;
                    l240 = l239;
                    l241 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l242 = s_i32_0;
                    ops::i32_store(vm, 0, l242, 0u32, l228)?;
                    ops::i32_store(vm, 0, l242, 4u32, l230)?;
                    ops::i32_store(vm, 0, l242, 8u32, l240)?;
                    ops::i64_store(vm, 0, l242, 16u32, l241)?;
                    l243 = l242;
                    l244 = l225;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, l226)?;
                    ops::i32_store(vm, 0, l245, 4u32, l243)?;
                    ops::i32_store(vm, 0, l245, 8u32, l244)?;
                    l246 = l245;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l246));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l224, 4u32)?;
                    l247 = s_i32_0;
                    s_i32_0 = l247;
                }
            }
            l248 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_25: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_26: {
                        if ops::i32_eq(l1, s_i32_1) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                        }
                    }
                }
            }
            l249 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_27: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
                }
            }
            l250 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l249, host)?;
            l251 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l214, 0u32)?;
            l252 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l248, 0u32)?;
            l253 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l254 = s_i32_0;
            ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
            ops::i32_store(vm, 0, l254, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l254, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l254, 16u32, l251)?;
            ops::i32_store(vm, 0, l254, 20u32, l252)?;
            ops::i32_store(vm, 0, l254, 24u32, l253)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l254, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l250, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l214, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_1, s_i32_2, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l248, 16u32)?;
            let __t30 = s_i32_0;
            let __t31 = s_i32_1;
            let __t32 = l3;
            let __t33 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t30, __t31, __t32, __t33);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_28: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l255 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l256 = s_i32_3;
            ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
            ops::i32_store(vm, 0, l256, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
            l257 = l256;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l258 = s_i32_3;
            ops::i32_store8(vm, 0, l258, 0u32, l255)?;
            ops::i32_store(vm, 0, l258, 4u32, l257)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, l3, l258, l5, host)?;
            l259 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l259, 0u32)?;
            'blk_29: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l259, 8u32)?;
                    l260 = s_i32_0;
                    l261 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l262 = s_i32_0;
                    ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                    ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                    l263 = l262;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l264 = s_i32_0;
                    ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
                    ops::i32_store(vm, 0, l264, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l264, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
                    l265 = l264;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l266 = s_i32_0;
                    ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                    ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                    l267 = l266;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    l269 = l268;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l270 = s_i32_0;
                    ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                    ops::i32_store(vm, 0, l270, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                    l271 = l270;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l272 = s_i32_0;
                    ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                    ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                    l273 = l272;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l274 = s_i32_0;
                    ops::i32_store(vm, 0, l274, 0u32, l267)?;
                    ops::i32_store(vm, 0, l274, 4u32, l269)?;
                    ops::i32_store(vm, 0, l274, 8u32, l271)?;
                    ops::i32_store(vm, 0, l274, 12u32, l273)?;
                    l275 = l274;
                    l276 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l277 = s_i32_0;
                    ops::i32_store(vm, 0, l277, 0u32, l263)?;
                    ops::i32_store(vm, 0, l277, 4u32, l265)?;
                    ops::i32_store(vm, 0, l277, 8u32, l275)?;
                    ops::i64_store(vm, 0, l277, 16u32, l276)?;
                    l278 = l277;
                    l279 = l260;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l280 = s_i32_0;
                    ops::i32_store(vm, 0, l280, 0u32, l261)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l280, 4u32, l278)?;
                    ops::i32_store(vm, 0, l280, 8u32, l279)?;
                    l281 = l280;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l281));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l259, 4u32)?;
                    l282 = s_i32_0;
                    s_i32_0 = l282;
                }
            }
            l283 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l283, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l284 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l284, 0u32)?;
            'blk_30: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l284, 8u32)?;
                    l285 = s_i32_0;
                    l286 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l287 = s_i32_0;
                    ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
                    ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
                    l288 = l287;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l289 = s_i32_0;
                    ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                    ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                    l290 = l289;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l291 = s_i32_0;
                    ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                    ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                    l292 = l291;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l293 = s_i32_0;
                    ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                    ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                    l294 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l295 = s_i32_0;
                    ops::i32_store(vm, 0, l295, 0u32, ops::i32_add(l295, 16i32))?;
                    ops::i32_store(vm, 0, l295, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l295, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l295, 12u32, 1i32)?;
                    l296 = l295;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l297 = s_i32_0;
                    ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                    ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                    l298 = l297;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l299 = s_i32_0;
                    ops::i32_store(vm, 0, l299, 0u32, l292)?;
                    ops::i32_store(vm, 0, l299, 4u32, l294)?;
                    ops::i32_store(vm, 0, l299, 8u32, l296)?;
                    ops::i32_store(vm, 0, l299, 12u32, l298)?;
                    l300 = l299;
                    l301 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l302 = s_i32_0;
                    ops::i32_store(vm, 0, l302, 0u32, l288)?;
                    ops::i32_store(vm, 0, l302, 4u32, l290)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l302, 8u32, l300)?;
                    ops::i64_store(vm, 0, l302, 16u32, l301)?;
                    l303 = l302;
                    l304 = l285;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l305 = s_i32_0;
                    ops::i32_store(vm, 0, l305, 0u32, l286)?;
                    ops::i32_store(vm, 0, l305, 4u32, l303)?;
                    ops::i32_store(vm, 0, l305, 8u32, l304)?;
                    l306 = l305;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l306));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l284, 4u32)?;
                    l307 = s_i32_0;
                    s_i32_0 = l307;
                }
            }
            l308 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l309 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l283, 0u32)?;
            l310 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l308, 0u32)?;
            l311 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l312 = s_i32_0;
            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
            ops::i32_store(vm, 0, l312, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l312, 16u32, l309)?;
            ops::i32_store(vm, 0, l312, 20u32, l310)?;
            ops::i32_store(vm, 0, l312, 24u32, l311)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l312, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l308, 0u32)?;
            s_i64_3 = ops::i64_load(vm, 0, l308, 8u32)?;
            let __t34 = s_i32_0;
            let __t35 = s_i32_1;
            let __t36 = l3;
            let __t37 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t34, __t35, __t36, __t37);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_31: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l313 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l314 = s_i32_3;
            ops::i32_store(vm, 0, l314, 0u32, ops::i32_add(l314, 16i32))?;
            ops::i32_store(vm, 0, l314, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 12u32, 1i32)?;
            l315 = l314;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l316 = s_i32_3;
            ops::i32_store8(vm, 0, l316, 0u32, l313)?;
            ops::i32_store(vm, 0, l316, 4u32, l315)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, l3, l316, l5, host)?;
            l317 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l317, 0u32)?;
            'blk_32: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l317, 8u32)?;
                    l318 = s_i32_0;
                    l319 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l320 = s_i32_0;
                    ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
                    ops::i32_store(vm, 0, l320, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l320, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
                    l321 = l320;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l322 = s_i32_0;
                    ops::i32_store(vm, 0, l322, 0u32, ops::i32_add(l322, 16i32))?;
                    ops::i32_store(vm, 0, l322, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l322, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l322, 12u32, 1i32)?;
                    l323 = l322;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l324 = s_i32_0;
                    ops::i32_store(vm, 0, l324, 0u32, ops::i32_add(l324, 16i32))?;
                    ops::i32_store(vm, 0, l324, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l324, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l324, 12u32, 1i32)?;
                    l325 = l324;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l326 = s_i32_0;
                    ops::i32_store(vm, 0, l326, 0u32, ops::i32_add(l326, 16i32))?;
                    ops::i32_store(vm, 0, l326, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l326, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l326, 12u32, 1i32)?;
                    l327 = l326;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l328 = s_i32_0;
                    ops::i32_store(vm, 0, l328, 0u32, ops::i32_add(l328, 16i32))?;
                    ops::i32_store(vm, 0, l328, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l328, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l328, 12u32, 1i32)?;
                    l329 = l328;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l330 = s_i32_0;
                    ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
                    ops::i32_store(vm, 0, l330, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l330, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
                    l331 = l330;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l332 = s_i32_0;
                    ops::i32_store(vm, 0, l332, 0u32, l325)?;
                    ops::i32_store(vm, 0, l332, 4u32, l327)?;
                    ops::i32_store(vm, 0, l332, 8u32, l329)?;
                    ops::i32_store(vm, 0, l332, 12u32, l331)?;
                    l333 = l332;
                    l334 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l335 = s_i32_0;
                    ops::i32_store(vm, 0, l335, 0u32, l321)?;
                    ops::i32_store(vm, 0, l335, 4u32, l323)?;
                    ops::i32_store(vm, 0, l335, 8u32, l333)?;
                    ops::i64_store(vm, 0, l335, 16u32, l334)?;
                    l336 = l335;
                    l337 = l318;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l338 = s_i32_0;
                    ops::i32_store(vm, 0, l338, 0u32, l319)?;
                    ops::i32_store(vm, 0, l338, 4u32, l336)?;
                    ops::i32_store(vm, 0, l338, 8u32, l337)?;
                    l339 = l338;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l339));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l317, 4u32)?;
                    l340 = s_i32_0;
                    s_i32_0 = l340;
                }
            }
            l341 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l341, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l3, s_i32_1, host)?;
            l342 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l342, 0u32)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l342, 4u32)?;
                    l343 = s_i32_0;
                    s_i32_0 = l343;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                }
            }
            l344 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l341, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l341, 16u32)?;
            let __t38 = s_i32_0;
            let __t39 = l344;
            let __t40 = l3;
            let __t41 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t38, __t39, __t40, __t41);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_34: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            let __t42 = l0;
            let __t43 = l2;
            let __t44 = l3;
            let __t45 = l4;
            let __t46 = l5;
            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 17usize, __t42, __t43, __t44, __t45, __t46);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_35: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l345 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l346 = s_i32_3;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l346, 0u32, ops::i32_add(l346, 16i32))?;
            ops::i32_store(vm, 0, l346, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l346, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l346, 12u32, 1i32)?;
            l347 = l346;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l348 = s_i32_3;
            ops::i32_store8(vm, 0, l348, 0u32, l345)?;
            ops::i32_store(vm, 0, l348, 4u32, l347)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, l3, l348, l5, host)?;
            l349 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l349, 0u32)?;
            'blk_36: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l349, 8u32)?;
                    l350 = s_i32_0;
                    l351 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l352 = s_i32_0;
                    ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
                    ops::i32_store(vm, 0, l352, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l352, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
                    l353 = l352;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l354 = s_i32_0;
                    ops::i32_store(vm, 0, l354, 0u32, ops::i32_add(l354, 16i32))?;
                    ops::i32_store(vm, 0, l354, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 12u32, 1i32)?;
                    l355 = l354;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l356 = s_i32_0;
                    ops::i32_store(vm, 0, l356, 0u32, ops::i32_add(l356, 16i32))?;
                    ops::i32_store(vm, 0, l356, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l356, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l356, 12u32, 1i32)?;
                    l357 = l356;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l358 = s_i32_0;
                    ops::i32_store(vm, 0, l358, 0u32, ops::i32_add(l358, 16i32))?;
                    ops::i32_store(vm, 0, l358, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l358, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l358, 12u32, 1i32)?;
                    l359 = l358;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l360 = s_i32_0;
                    ops::i32_store(vm, 0, l360, 0u32, ops::i32_add(l360, 16i32))?;
                    ops::i32_store(vm, 0, l360, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l360, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l360, 12u32, 1i32)?;
                    l361 = l360;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l362 = s_i32_0;
                    ops::i32_store(vm, 0, l362, 0u32, ops::i32_add(l362, 16i32))?;
                    ops::i32_store(vm, 0, l362, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l362, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l362, 12u32, 1i32)?;
                    l363 = l362;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l364 = s_i32_0;
                    ops::i32_store(vm, 0, l364, 0u32, l357)?;
                    ops::i32_store(vm, 0, l364, 4u32, l359)?;
                    ops::i32_store(vm, 0, l364, 8u32, l361)?;
                    ops::i32_store(vm, 0, l364, 12u32, l363)?;
                    l365 = l364;
                    l366 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l367 = s_i32_0;
                    ops::i32_store(vm, 0, l367, 0u32, l353)?;
                    ops::i32_store(vm, 0, l367, 4u32, l355)?;
                    ops::i32_store(vm, 0, l367, 8u32, l365)?;
                    ops::i64_store(vm, 0, l367, 16u32, l366)?;
                    l368 = l367;
                    l369 = l350;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l370 = s_i32_0;
                    ops::i32_store(vm, 0, l370, 0u32, l351)?;
                    ops::i32_store(vm, 0, l370, 4u32, l368)?;
                    ops::i32_store(vm, 0, l370, 8u32, l369)?;
                    l371 = l370;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l371));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l349, 4u32)?;
                    l372 = s_i32_0;
                    s_i32_0 = l372;
                }
            }
            l373 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l373, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l373, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
                    l374 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l374, 0u32)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l374, 4u32)?;
                            l375 = s_i32_0;
                            s_i32_0 = l375;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                        }
                    }
                }
            }
            l376 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l373, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l373, 16u32)?;
            let __t47 = s_i32_0;
            let __t48 = l376;
            let __t49 = l3;
            let __t50 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 10usize, __t47, __t48, __t49, __t50);
        } else {
        }
    }
    l377 = 11i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l378 = s_i32_0;
    ops::i32_store(vm, 0, l378, 0u32, l377)?;
    let __t51 = l378;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t51);
    }

    #[inline(never)]
    pub fn f_6e87c76061d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6e87c76061d4_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cb7ff2b1e815_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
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
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 14i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l6)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l5, host)?;
    l8 = s_i32_0;
    l9 = ops::i64_add(l5, 1i64);
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l8, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            let __t1 = s_i32_0;
            let __t2 = s_i32_1;
            let __t3 = l2;
            let __t4 = l9;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l11 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l11)?;
                    let __t5 = l12;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t5);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l13 = s_i32_0;
                    l14 = l0;
                    l15 = ops::i64_add(l5, 1i64);
                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l16 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, l15, host)?;
                            l17 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l18 = s_i32_0;
                            ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                            ops::i32_store(vm, 0, l18, 4u32, l17)?;
                            s_i32_0 = l18;
                        } else {
                            l19 = 0i32;
                            l20 = 0i64;
                            l21 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_0;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                            ops::i32_store(vm, 0, l24, 4u32, l23)?;
                            s_i32_0 = l24;
                        }
                    }
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                            l26 = s_i32_0;
                            s_i32_0 = l26;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                        }
                    }
                    l27 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
                    s_i64_3 = ops::i64_load(vm, 0, l13, 8u32)?;
                    let __t6 = s_i32_0;
                    let __t7 = s_i32_1;
                    let __t8 = l2;
                    let __t9 = s_i64_3;
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t6, __t7, __t8, __t9);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l0, l5, s_i32_2, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l29 = 11i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l29)?;
                    let __t10 = l30;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t10);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    l32 = s_i32_1;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    l33 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l34, 16u32, l32)?;
                    ops::i32_store(vm, 0, l34, 20u32, l33)?;
                    s_i64_3 = ops::i64_load(vm, 0, l31, 8u32)?;
                    let __t11 = s_i32_0;
                    let __t12 = l34;
                    let __t13 = l2;
                    let __t14 = s_i64_3;
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t11, __t12, __t13, __t14);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l0, l5, s_i32_2, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l36)?;
                    let __t15 = l37;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t15);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l5, 2i64), host)?;
                    l39 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    'blk_13: {
                        if ops::i32_eq(l39, s_i32_1) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        }
                    }
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    s_i64_3 = ops::i64_load(vm, 0, l38, 8u32)?;
                    let __t16 = s_i32_0;
                    let __t17 = l40;
                    let __t18 = l2;
                    let __t19 = s_i64_3;
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t16, __t17, __t18, __t19);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_14: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l9, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l42)?;
                    let __t20 = l43;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t20);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                    s_i64_3 = ops::i64_load(vm, 0, l44, 8u32)?;
                    let __t21 = s_i32_0;
                    let __t22 = s_i32_1;
                    let __t23 = l2;
                    let __t24 = s_i64_3;
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t21, __t22, __t23, __t24);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_16: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            let __t25 = l0;
            let __t26 = l9;
            let __t27 = l2;
            let __t28 = l3;
            let __t29 = l4;
            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 13usize, __t25, __t26, __t27, __t28, __t29);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l9, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l46 = s_i32_0;
                    l47 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l53)?;
                    ops::i32_store(vm, 0, l60, 4u32, l55)?;
                    ops::i32_store(vm, 0, l60, 8u32, l57)?;
                    ops::i32_store(vm, 0, l60, 12u32, l59)?;
                    l61 = l60;
                    l62 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, l49)?;
                    ops::i32_store(vm, 0, l63, 4u32, l51)?;
                    ops::i32_store(vm, 0, l63, 8u32, l61)?;
                    ops::i64_store(vm, 0, l63, 16u32, l62)?;
                    l64 = l63;
                    l65 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l47)?;
                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l67));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                    l68 = s_i32_0;
                    s_i32_0 = l68;
                }
            }
            l69 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l70 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l70)?;
                    let __t30 = l71;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t30);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l69, 8u32)?;
            l72 = 1i32;
            s_i32_3 = vm.get_mapped_i32(g_map, 17usize)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_3, host)?;
            l73 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l74 = s_i32_3;
            ops::i32_store8(vm, 0, l74, 0u32, l72)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            vm.enter_call()?;
            let __call_res = Self::f_cb7ff2b1e815(vm, dispatch, g_map, c_map, l0, s_i64_1, l2, l74, l4, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l75, 8u32)?;
                    l76 = s_i32_0;
                    l77 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l80 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    l85 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, l83)?;
                    ops::i32_store(vm, 0, l90, 4u32, l85)?;
                    ops::i32_store(vm, 0, l90, 8u32, l87)?;
                    ops::i32_store(vm, 0, l90, 12u32, l89)?;
                    l91 = l90;
                    l92 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l79)?;
                    ops::i32_store(vm, 0, l93, 4u32, l81)?;
                    ops::i32_store(vm, 0, l93, 8u32, l91)?;
                    ops::i64_store(vm, 0, l93, 16u32, l92)?;
                    l94 = l93;
                    l95 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, l77)?;
                    ops::i32_store(vm, 0, l96, 4u32, l94)?;
                    ops::i32_store(vm, 0, l96, 8u32, l95)?;
                    l97 = l96;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l97));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = l98;
                }
            }
            l99 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
            l101 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 3i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l103, 16u32, l100)?;
            ops::i32_store(vm, 0, l103, 20u32, l101)?;
            ops::i32_store(vm, 0, l103, 24u32, l102)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l103, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l69, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, s_i32_2, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l99, 16u32)?;
            let __t31 = s_i32_0;
            let __t32 = s_i32_1;
            let __t33 = l2;
            let __t34 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t31, __t32, __t33, __t34);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_21: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l9, host)?;
            l104 = s_i64_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l105 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            l106 = l107;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l104, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l104 = ops::i64_add(l104, 1i64);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l104, host)?;
                    l108 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l108, 8u32)?;
                            l109 = s_i32_0;
                            l110 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                            l112 = l111;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                            l114 = l113;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l115 = s_i32_0;
                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                            l116 = l115;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                            l122 = l121;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store(vm, 0, l123, 0u32, l116)?;
                            ops::i32_store(vm, 0, l123, 4u32, l118)?;
                            ops::i32_store(vm, 0, l123, 8u32, l120)?;
                            ops::i32_store(vm, 0, l123, 12u32, l122)?;
                            l124 = l123;
                            l125 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l126 = s_i32_0;
                            ops::i32_store(vm, 0, l126, 0u32, l112)?;
                            ops::i32_store(vm, 0, l126, 4u32, l114)?;
                            ops::i32_store(vm, 0, l126, 8u32, l124)?;
                            ops::i64_store(vm, 0, l126, 16u32, l125)?;
                            l127 = l126;
                            l128 = l109;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store(vm, 0, l129, 0u32, l110)?;
                            ops::i32_store(vm, 0, l129, 4u32, l127)?;
                            ops::i32_store(vm, 0, l129, 8u32, l128)?;
                            l130 = l129;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l130));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
                            l131 = s_i32_0;
                            s_i32_0 = l131;
                        }
                    }
                    l132 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l133 = 17i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l134 = s_i32_0;
                            ops::i32_store(vm, 0, l134, 0u32, l133)?;
                            vm.deduct_1(host)?;
                            let __t35 = l134;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                    l106 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l132, 8u32)?;
                    l104 = s_i64_0;
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l0, l104, host)?;
            l135 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l136 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l137 = s_i32_0;
                    ops::i32_store(vm, 0, l137, 0u32, l136)?;
                    let __t36 = l137;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t36);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                    l138 = s_i32_0;
                    s_i32_0 = l138;
                }
            }
            l139 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
            'blk_26: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = l106;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l139, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l2, s_i32_1, host)?;
                    l140 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l140, 0u32)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l140, 4u32)?;
                            l141 = s_i32_0;
                            s_i32_0 = l141;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        }
                    }
                }
            }
            l142 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l143 = s_i32_0;
            l144 = l105;
            s_i32_0 = ops::i32_load(vm, 0, l139, 4u32)?;
            l145 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l146 = s_i32_0;
            ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
            ops::i32_store(vm, 0, l146, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l146, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l146, 16u32, l143)?;
            ops::i32_store(vm, 0, l146, 20u32, l144)?;
            ops::i32_store(vm, 0, l146, 24u32, l145)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l146, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l139, 8u32)?;
            let __t37 = s_i32_0;
            let __t38 = l142;
            let __t39 = l2;
            let __t40 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t37, __t38, __t39, __t40);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_28: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l8, s_i32_1);
        }
    }
    'blk_29: {
        if s_i32_0 != 0 {
            let __t41 = l0;
            let __t42 = l8;
            let __t43 = l9;
            let __t44 = l2;
            let __t45 = l4;
            return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 18usize, __t41, __t42, __t43, __t44, __t45);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_30: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            let __t46 = l0;
            let __t47 = l9;
            let __t48 = l2;
            let __t49 = l4;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 19usize, __t46, __t47, __t48, __t49);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_31: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            let __t50 = l0;
            let __t51 = l9;
            let __t52 = l2;
            let __t53 = l4;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 20usize, __t50, __t51, __t52, __t53);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_32: {
        if ops::i32_eq(l8, s_i32_1) != 0 {
            let __t54 = l0;
            let __t55 = l9;
            let __t56 = l2;
            let __t57 = l3;
            let __t58 = l4;
            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 21usize, __t54, __t55, __t56, __t57, __t58);
        } else {
        }
    }
    let __t59 = l0;
    let __t60 = l5;
    let __t61 = l8;
    let __t62 = l9;
    let __t63 = l2;
    let __t64 = l3;
    let __t65 = l4;
    return dispatch.tail_step_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(c_map, 22usize, __t59, __t60, __t61, __t62, __t63, __t64, __t65);
    }

    #[inline(never)]
    pub fn f_cb7ff2b1e815(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cb7ff2b1e815_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bfe9ea7e1d30_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l111: i64 = 0i64;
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
    let mut l152: i64 = 0i64;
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
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l7 = 1i32;
            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host)?;
            l8 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l9 = s_i32_3;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, l4, l9, l6, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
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
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l18)?;
                    ops::i32_store(vm, 0, l25, 4u32, l20)?;
                    ops::i32_store(vm, 0, l25, 8u32, l22)?;
                    ops::i32_store(vm, 0, l25, 12u32, l24)?;
                    l26 = l25;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l14)?;
                    ops::i32_store(vm, 0, l28, 4u32, l16)?;
                    ops::i32_store(vm, 0, l28, 8u32, l26)?;
                    ops::i64_store(vm, 0, l28, 16u32, l27)?;
                    l29 = l28;
                    l30 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l12)?;
                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                }
            }
            l34 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l34, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l4, l5, l6, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                    l36 = s_i32_0;
                    l37 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, l43)?;
                    ops::i32_store(vm, 0, l50, 4u32, l45)?;
                    ops::i32_store(vm, 0, l50, 8u32, l47)?;
                    ops::i32_store(vm, 0, l50, 12u32, l49)?;
                    l51 = l50;
                    l52 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l39)?;
                    ops::i32_store(vm, 0, l53, 4u32, l41)?;
                    ops::i32_store(vm, 0, l53, 8u32, l51)?;
                    ops::i64_store(vm, 0, l53, 16u32, l52)?;
                    l54 = l53;
                    l55 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l37)?;
                    ops::i32_store(vm, 0, l56, 4u32, l54)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l58 = s_i32_0;
                    s_i32_0 = l58;
                }
            }
            l59 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l59, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l4, l5, l6, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                    l61 = s_i32_0;
                    l62 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, l68)?;
                    ops::i32_store(vm, 0, l75, 4u32, l70)?;
                    ops::i32_store(vm, 0, l75, 8u32, l72)?;
                    ops::i32_store(vm, 0, l75, 12u32, l74)?;
                    l76 = l75;
                    l77 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l64)?;
                    ops::i32_store(vm, 0, l78, 4u32, l66)?;
                    ops::i32_store(vm, 0, l78, 8u32, l76)?;
                    ops::i64_store(vm, 0, l78, 16u32, l77)?;
                    l79 = l78;
                    l80 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l62)?;
                    ops::i32_store(vm, 0, l81, 4u32, l79)?;
                    ops::i32_store(vm, 0, l81, 8u32, l80)?;
                    l82 = l81;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = l83;
                }
            }
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                        }
                    }
                }
            }
            l85 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l86 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            l88 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l90, 16u32, l86)?;
            ops::i32_store(vm, 0, l90, 20u32, l87)?;
            ops::i32_store(vm, 0, l90, 24u32, l88)?;
            ops::i32_store(vm, 0, l90, 28u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l90, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l84, 16u32)?;
            let __t0 = s_i32_0;
            let __t1 = l85;
            let __t2 = l4;
            let __t3 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l91 = 1i32;
            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host)?;
            l92 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l93 = s_i32_3;
            ops::i32_store8(vm, 0, l93, 0u32, l91)?;
            ops::i32_store(vm, 0, l93, 4u32, l92)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, l4, l93, l6, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l95 = s_i32_0;
                    l96 = 1i32;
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
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    l100 = l99;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l107 = s_i32_0;
                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                    l108 = l107;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, l102)?;
                    ops::i32_store(vm, 0, l109, 4u32, l104)?;
                    ops::i32_store(vm, 0, l109, 8u32, l106)?;
                    ops::i32_store(vm, 0, l109, 12u32, l108)?;
                    l110 = l109;
                    l111 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, l98)?;
                    ops::i32_store(vm, 0, l112, 4u32, l100)?;
                    ops::i32_store(vm, 0, l112, 8u32, l110)?;
                    ops::i64_store(vm, 0, l112, 16u32, l111)?;
                    l113 = l112;
                    l114 = l95;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l96)?;
                    ops::i32_store(vm, 0, l115, 4u32, l113)?;
                    ops::i32_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l116));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                    l117 = s_i32_0;
                    s_i32_0 = l117;
                }
            }
            l118 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l118, 16u32)?;
            l119 = 0i32;
            vm.deduct_1(host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l120 = s_i32_3;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l122 = s_i32_3;
            ops::i32_store8(vm, 0, l122, 0u32, l119)?;
            ops::i32_store(vm, 0, l122, 4u32, l121)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l4, l122, l6, host)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l123, 8u32)?;
                    l124 = s_i32_0;
                    l125 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    l127 = l126;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    l129 = l128;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l130 = s_i32_0;
                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                    l131 = l130;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l132 = s_i32_0;
                    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                    ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                    l133 = l132;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l134 = s_i32_0;
                    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                    ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                    l135 = l134;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    l137 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, l131)?;
                    ops::i32_store(vm, 0, l138, 4u32, l133)?;
                    ops::i32_store(vm, 0, l138, 8u32, l135)?;
                    ops::i32_store(vm, 0, l138, 12u32, l137)?;
                    l139 = l138;
                    l140 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store(vm, 0, l141, 0u32, l127)?;
                    ops::i32_store(vm, 0, l141, 4u32, l129)?;
                    ops::i32_store(vm, 0, l141, 8u32, l139)?;
                    ops::i64_store(vm, 0, l141, 16u32, l140)?;
                    l142 = l141;
                    l143 = l124;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l144 = s_i32_0;
                    ops::i32_store(vm, 0, l144, 0u32, l125)?;
                    ops::i32_store(vm, 0, l144, 4u32, l142)?;
                    ops::i32_store(vm, 0, l144, 8u32, l143)?;
                    l145 = l144;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l145));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                    l146 = s_i32_0;
                    s_i32_0 = l146;
                }
            }
            l147 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l148 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
            l149 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l147, 0u32)?;
            l150 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l151, 16u32, l148)?;
            ops::i32_store(vm, 0, l151, 20u32, l149)?;
            ops::i32_store(vm, 0, l151, 24u32, l150)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l151, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l147, 16u32)?;
            let __t4 = s_i32_0;
            let __t5 = s_i32_1;
            let __t6 = l4;
            let __t7 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            let __t8 = l0;
            let __t9 = l3;
            let __t10 = l4;
            let __t11 = l6;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(l2, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            let __t12 = s_i32_0;
            let __t13 = s_i32_1;
            let __t14 = l4;
            let __t15 = l3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t12, __t13, __t14, __t15);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_14: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l3, host)?;
            l152 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l152, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                    l153 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    l154 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l155, 16u32, l153)?;
                    ops::i32_store(vm, 0, l155, 20u32, l154)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    let __t16 = l155;
                    let __t17 = s_i32_1;
                    let __t18 = l4;
                    let __t19 = ops::i64_add(l152, 1i64);
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            l156 = 1i32;
            l157 = l6;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l158 = s_i32_3;
            ops::i32_store8(vm, 0, l158, 0u32, l156)?;
            ops::i32_store(vm, 0, l158, 4u32, l157)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l152, l4, l158, l6, host)?;
            l159 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l159, 0u32)?;
            'blk_16: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l159, 8u32)?;
                    l160 = s_i32_0;
                    l161 = 1i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store(vm, 0, l174, 0u32, l167)?;
                    ops::i32_store(vm, 0, l174, 4u32, l169)?;
                    ops::i32_store(vm, 0, l174, 8u32, l171)?;
                    ops::i32_store(vm, 0, l174, 12u32, l173)?;
                    l175 = l174;
                    l176 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store(vm, 0, l177, 0u32, l163)?;
                    ops::i32_store(vm, 0, l177, 4u32, l165)?;
                    ops::i32_store(vm, 0, l177, 8u32, l175)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l177, 16u32, l176)?;
                    l178 = l177;
                    l179 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store(vm, 0, l180, 0u32, l161)?;
                    ops::i32_store(vm, 0, l180, 4u32, l178)?;
                    ops::i32_store(vm, 0, l180, 8u32, l179)?;
                    l181 = l180;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l181));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l159, 4u32)?;
                    l182 = s_i32_0;
                    s_i32_0 = l182;
                }
            }
            l183 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l183, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l183, 16u32)?;
            let __t20 = s_i32_0;
            let __t21 = s_i32_1;
            let __t22 = l4;
            let __t23 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t20, __t21, __t22, __t23);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            let __t24 = s_i32_0;
            let __t25 = s_i32_1;
            let __t26 = l4;
            let __t27 = l3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 7usize, __t24, __t25, __t26, __t27);
        } else {
        }
    }
    let __t28 = l0;
    let __t29 = l1;
    let __t30 = l2;
    let __t31 = l3;
    let __t32 = l4;
    let __t33 = l5;
    let __t34 = l6;
    return dispatch.tail_step_p_i32_i64_i32_i64_i32_i32_i32_ret_i32(c_map, 12usize, __t28, __t29, __t30, __t31, __t32, __t33, __t34);
    }

    #[inline(never)]
    pub fn f_bfe9ea7e1d30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bfe9ea7e1d30_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_933676cd529b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l28: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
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
    let mut l147: i64 = 0i64;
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
    let mut l176: i64 = 0i64;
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
    let mut l205: i64 = 0i64;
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
    let mut l244: i64 = 0i64;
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
    let mut l269: i64 = 0i64;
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
    let mut l305: i64 = 0i64;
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
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i64 = 0i64;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_3;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_3;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l10, l6, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    l12 = s_i32_0;
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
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
                    ops::i32_store(vm, 0, l26, 0u32, l19)?;
                    ops::i32_store(vm, 0, l26, 4u32, l21)?;
                    ops::i32_store(vm, 0, l26, 8u32, l23)?;
                    ops::i32_store(vm, 0, l26, 12u32, l25)?;
                    l27 = l26;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l15)?;
                    ops::i32_store(vm, 0, l29, 4u32, l17)?;
                    ops::i32_store(vm, 0, l29, 8u32, l27)?;
                    ops::i64_store(vm, 0, l29, 16u32, l28)?;
                    l30 = l29;
                    l31 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l13)?;
                    ops::i32_store(vm, 0, l32, 4u32, l30)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            l36 = l0;
            l37 = l1;
            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l38 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l36, l37, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    s_i32_0 = l40;
                } else {
                    l41 = 0i32;
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l41)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = l46;
                }
            }
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = l48;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                }
            }
            l49 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l49, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l35, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, s_i32_2, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l35, 16u32)?;
            let __t0 = s_i32_0;
            let __t1 = s_i32_1;
            let __t2 = l4;
            let __t3 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l50 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_3;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l53 = s_i32_3;
            ops::i32_store8(vm, 0, l53, 0u32, l50)?;
            ops::i32_store(vm, 0, l53, 4u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l53, l6, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                    l55 = s_i32_0;
                    l56 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l62)?;
                    ops::i32_store(vm, 0, l69, 4u32, l64)?;
                    ops::i32_store(vm, 0, l69, 8u32, l66)?;
                    ops::i32_store(vm, 0, l69, 12u32, l68)?;
                    l70 = l69;
                    l71 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l58)?;
                    ops::i32_store(vm, 0, l72, 4u32, l60)?;
                    ops::i32_store(vm, 0, l72, 8u32, l70)?;
                    ops::i64_store(vm, 0, l72, 16u32, l71)?;
                    l73 = l72;
                    l74 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, l56)?;
                    ops::i32_store(vm, 0, l75, 4u32, l73)?;
                    ops::i32_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                    l77 = s_i32_0;
                    s_i32_0 = l77;
                }
            }
            l78 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l78, 16u32)?;
            l79 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_3;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            vm.deduct_1(host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l82 = s_i32_3;
            ops::i32_store8(vm, 0, l82, 0u32, l79)?;
            ops::i32_store(vm, 0, l82, 4u32, l81)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l4, l82, l6, host)?;
            l83 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                    l84 = s_i32_0;
                    l85 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    l91 = l90;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    l93 = l92;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    l95 = l94;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    l97 = l96;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l91)?;
                    ops::i32_store(vm, 0, l98, 4u32, l93)?;
                    ops::i32_store(vm, 0, l98, 8u32, l95)?;
                    ops::i32_store(vm, 0, l98, 12u32, l97)?;
                    l99 = l98;
                    l100 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, l87)?;
                    ops::i32_store(vm, 0, l101, 4u32, l89)?;
                    ops::i32_store(vm, 0, l101, 8u32, l99)?;
                    ops::i64_store(vm, 0, l101, 16u32, l100)?;
                    l102 = l101;
                    l103 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l85)?;
                    ops::i32_store(vm, 0, l104, 4u32, l102)?;
                    ops::i32_store(vm, 0, l104, 8u32, l103)?;
                    l105 = l104;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l105));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                    l106 = s_i32_0;
                    s_i32_0 = l106;
                }
            }
            l107 = s_i32_0;
            l108 = l0;
            l109 = l1;
            s_i32_1 = ops::i32_load(vm, 0, l108, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l109, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l110 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l108, l109, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store8(vm, 0, l112, 0u32, l110)?;
                    ops::i32_store(vm, 0, l112, 4u32, l111)?;
                    s_i32_0 = l112;
                } else {
                    l113 = 0i32;
                    l114 = 0i64;
                    l115 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i64_store(vm, 0, l116, 0u32, l114)?;
                    ops::i64_store(vm, 0, l116, 8u32, l115)?;
                    l117 = l116;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store8(vm, 0, l118, 0u32, l113)?;
                    ops::i32_store(vm, 0, l118, 4u32, l117)?;
                    s_i32_0 = l118;
                }
            }
            l119 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
                    l120 = s_i32_0;
                    s_i32_0 = l120;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                }
            }
            l121 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l121, host)?;
            l122 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l124 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l125, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l125, 16u32, l122)?;
            ops::i32_store(vm, 0, l125, 20u32, l123)?;
            ops::i32_store(vm, 0, l125, 24u32, l124)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l125, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l78, 4u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l107, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l2, s_i32_2, s_i32_3, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l107, 16u32)?;
            let __t4 = s_i32_0;
            let __t5 = s_i32_1;
            let __t6 = l4;
            let __t7 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l126 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_3;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l129 = s_i32_3;
            ops::i32_store8(vm, 0, l129, 0u32, l126)?;
            ops::i32_store(vm, 0, l129, 4u32, l128)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l129, l6, host)?;
            l130 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
            'blk_12: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l130, 8u32)?;
                    l131 = s_i32_0;
                    l132 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l133 = s_i32_0;
                    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                    l134 = l133;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                    l136 = l135;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l137 = s_i32_0;
                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                    l138 = l137;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l139 = s_i32_0;
                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                    l140 = l139;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                    l142 = l141;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l143 = s_i32_0;
                    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                    l144 = l143;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store(vm, 0, l145, 0u32, l138)?;
                    ops::i32_store(vm, 0, l145, 4u32, l140)?;
                    ops::i32_store(vm, 0, l145, 8u32, l142)?;
                    ops::i32_store(vm, 0, l145, 12u32, l144)?;
                    l146 = l145;
                    l147 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store(vm, 0, l148, 0u32, l134)?;
                    ops::i32_store(vm, 0, l148, 4u32, l136)?;
                    ops::i32_store(vm, 0, l148, 8u32, l146)?;
                    ops::i64_store(vm, 0, l148, 16u32, l147)?;
                    l149 = l148;
                    l150 = l131;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store(vm, 0, l151, 0u32, l132)?;
                    ops::i32_store(vm, 0, l151, 4u32, l149)?;
                    ops::i32_store(vm, 0, l151, 8u32, l150)?;
                    l152 = l151;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l152));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
                    l153 = s_i32_0;
                    s_i32_0 = l153;
                }
            }
            l154 = s_i32_0;
            vm.deduct_1(host)?;
            s_i64_1 = ops::i64_load(vm, 0, l154, 16u32)?;
            l155 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l156 = s_i32_3;
            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
            ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
            l157 = l156;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l158 = s_i32_3;
            ops::i32_store8(vm, 0, l158, 0u32, l155)?;
            ops::i32_store(vm, 0, l158, 4u32, l157)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l4, l158, l6, host)?;
            l159 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l159, 0u32)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l159, 8u32)?;
                    l160 = s_i32_0;
                    l161 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                    l163 = l162;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                    ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                    l167 = l166;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store(vm, 0, l174, 0u32, l167)?;
                    ops::i32_store(vm, 0, l174, 4u32, l169)?;
                    ops::i32_store(vm, 0, l174, 8u32, l171)?;
                    ops::i32_store(vm, 0, l174, 12u32, l173)?;
                    l175 = l174;
                    l176 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store(vm, 0, l177, 0u32, l163)?;
                    ops::i32_store(vm, 0, l177, 4u32, l165)?;
                    ops::i32_store(vm, 0, l177, 8u32, l175)?;
                    ops::i64_store(vm, 0, l177, 16u32, l176)?;
                    l178 = l177;
                    l179 = l160;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store(vm, 0, l180, 0u32, l161)?;
                    ops::i32_store(vm, 0, l180, 4u32, l178)?;
                    ops::i32_store(vm, 0, l180, 8u32, l179)?;
                    l181 = l180;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l181));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l159, 4u32)?;
                    l182 = s_i32_0;
                    s_i32_0 = l182;
                }
            }
            l183 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l183, 16u32)?;
            l184 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l185 = s_i32_3;
            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
            l186 = l185;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l187 = s_i32_3;
            ops::i32_store8(vm, 0, l187, 0u32, l184)?;
            ops::i32_store(vm, 0, l187, 4u32, l186)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l4, l187, l6, host)?;
            l188 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l188, 0u32)?;
            vm.deduct_1(host)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
                    l189 = s_i32_0;
                    l190 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l191 = s_i32_0;
                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                    l192 = l191;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l193 = s_i32_0;
                    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
                    ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
                    l194 = l193;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l199 = s_i32_0;
                    ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                    ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                    l200 = l199;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l201 = s_i32_0;
                    ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
                    ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
                    l202 = l201;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l203 = s_i32_0;
                    ops::i32_store(vm, 0, l203, 0u32, l196)?;
                    ops::i32_store(vm, 0, l203, 4u32, l198)?;
                    ops::i32_store(vm, 0, l203, 8u32, l200)?;
                    ops::i32_store(vm, 0, l203, 12u32, l202)?;
                    l204 = l203;
                    l205 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l206 = s_i32_0;
                    ops::i32_store(vm, 0, l206, 0u32, l192)?;
                    ops::i32_store(vm, 0, l206, 4u32, l194)?;
                    ops::i32_store(vm, 0, l206, 8u32, l204)?;
                    ops::i64_store(vm, 0, l206, 16u32, l205)?;
                    l207 = l206;
                    l208 = l189;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l209 = s_i32_0;
                    ops::i32_store(vm, 0, l209, 0u32, l190)?;
                    ops::i32_store(vm, 0, l209, 4u32, l207)?;
                    ops::i32_store(vm, 0, l209, 8u32, l208)?;
                    l210 = l209;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l210));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l188, 4u32)?;
                    l211 = s_i32_0;
                    s_i32_0 = l211;
                }
            }
            l212 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l2, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                }
            }
            l213 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            'blk_16: {
                if ops::i32_eq(l2, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l154, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    l214 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                    l215 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l216 = s_i32_0;
                    ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                    ops::i32_store(vm, 0, l216, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l216, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l216, 16u32, l214)?;
                    ops::i32_store(vm, 0, l216, 20u32, l215)?;
                    s_i32_0 = l216;
                }
            }
            l217 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l213, host)?;
            l218 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l154, 0u32)?;
            l219 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l183, 0u32)?;
            l220 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l212, 0u32)?;
            l221 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l222 = s_i32_0;
            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
            ops::i32_store(vm, 0, l222, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l222, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l222, 16u32, l218)?;
            ops::i32_store(vm, 0, l222, 20u32, l219)?;
            ops::i32_store(vm, 0, l222, 24u32, l220)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l222, 28u32, l221)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l222, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l212, 16u32)?;
            let __t8 = s_i32_0;
            let __t9 = l217;
            let __t10 = l4;
            let __t11 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l223 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l224 = s_i32_3;
            ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
            ops::i32_store(vm, 0, l224, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l224, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
            l225 = l224;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l226 = s_i32_3;
            ops::i32_store8(vm, 0, l226, 0u32, l223)?;
            ops::i32_store(vm, 0, l226, 4u32, l225)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l226, l6, host)?;
            l227 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l227, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l227, 8u32)?;
                    l228 = s_i32_0;
                    l229 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l230 = s_i32_0;
                    ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                    ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                    l231 = l230;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l232 = s_i32_0;
                    ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                    ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                    l233 = l232;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l234 = s_i32_0;
                    ops::i32_store(vm, 0, l234, 0u32, ops::i32_add(l234, 16i32))?;
                    ops::i32_store(vm, 0, l234, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l234, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l234, 12u32, 1i32)?;
                    l235 = l234;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l236 = s_i32_0;
                    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                    ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                    l237 = l236;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l238 = s_i32_0;
                    ops::i32_store(vm, 0, l238, 0u32, ops::i32_add(l238, 16i32))?;
                    ops::i32_store(vm, 0, l238, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l238, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l238, 12u32, 1i32)?;
                    l239 = l238;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l240 = s_i32_0;
                    ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                    ops::i32_store(vm, 0, l240, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                    l241 = l240;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l242 = s_i32_0;
                    ops::i32_store(vm, 0, l242, 0u32, l235)?;
                    ops::i32_store(vm, 0, l242, 4u32, l237)?;
                    ops::i32_store(vm, 0, l242, 8u32, l239)?;
                    ops::i32_store(vm, 0, l242, 12u32, l241)?;
                    l243 = l242;
                    l244 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, l231)?;
                    ops::i32_store(vm, 0, l245, 4u32, l233)?;
                    ops::i32_store(vm, 0, l245, 8u32, l243)?;
                    ops::i64_store(vm, 0, l245, 16u32, l244)?;
                    l246 = l245;
                    l247 = l228;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l248 = s_i32_0;
                    ops::i32_store(vm, 0, l248, 0u32, l229)?;
                    ops::i32_store(vm, 0, l248, 4u32, l246)?;
                    ops::i32_store(vm, 0, l248, 8u32, l247)?;
                    vm.deduct_1(host)?;
                    l249 = l248;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l249));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l227, 4u32)?;
                    l250 = s_i32_0;
                    s_i32_0 = l250;
                }
            }
            l251 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l251, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l252 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l252, 0u32)?;
            'blk_19: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l252, 8u32)?;
                    l253 = s_i32_0;
                    l254 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l255 = s_i32_0;
                    ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                    ops::i32_store(vm, 0, l255, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l255, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                    l256 = l255;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l257 = s_i32_0;
                    ops::i32_store(vm, 0, l257, 0u32, ops::i32_add(l257, 16i32))?;
                    ops::i32_store(vm, 0, l257, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l257, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l257, 12u32, 1i32)?;
                    l258 = l257;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l259 = s_i32_0;
                    ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
                    ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
                    l260 = l259;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l261 = s_i32_0;
                    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
                    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
                    l262 = l261;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l263 = s_i32_0;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    l264 = l263;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l265 = s_i32_0;
                    ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
                    ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
                    l266 = l265;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l267 = s_i32_0;
                    ops::i32_store(vm, 0, l267, 0u32, l260)?;
                    ops::i32_store(vm, 0, l267, 4u32, l262)?;
                    ops::i32_store(vm, 0, l267, 8u32, l264)?;
                    ops::i32_store(vm, 0, l267, 12u32, l266)?;
                    l268 = l267;
                    l269 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l270 = s_i32_0;
                    ops::i32_store(vm, 0, l270, 0u32, l256)?;
                    ops::i32_store(vm, 0, l270, 4u32, l258)?;
                    ops::i32_store(vm, 0, l270, 8u32, l268)?;
                    ops::i64_store(vm, 0, l270, 16u32, l269)?;
                    l271 = l270;
                    vm.deduct_1(host)?;
                    l272 = l253;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l273 = s_i32_0;
                    ops::i32_store(vm, 0, l273, 0u32, l254)?;
                    ops::i32_store(vm, 0, l273, 4u32, l271)?;
                    ops::i32_store(vm, 0, l273, 8u32, l272)?;
                    l274 = l273;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l274));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l252, 4u32)?;
                    l275 = s_i32_0;
                    s_i32_0 = l275;
                }
            }
            l276 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l276, 4u32)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l277 = 17i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l278 = s_i32_0;
                    ops::i32_store(vm, 0, l278, 0u32, l277)?;
                    let __t12 = l278;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 14usize, __t12);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l251, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l251, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l276, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l276, 0u32)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l276, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                        }
                    }
                }
            }
            l279 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l280 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
            l281 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l276, 0u32)?;
            l282 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l283 = s_i32_0;
            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
            ops::i32_store(vm, 0, l283, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l283, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l283, 16u32, l280)?;
            ops::i32_store(vm, 0, l283, 20u32, l281)?;
            ops::i32_store(vm, 0, l283, 24u32, l282)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l283, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l276, 8u32)?;
            let __t13 = s_i32_0;
            let __t14 = l279;
            let __t15 = l4;
            let __t16 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t13, __t14, __t15, __t16);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    'blk_23: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l284 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l285 = s_i32_3;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            l286 = l285;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l287 = s_i32_3;
            ops::i32_store8(vm, 0, l287, 0u32, l284)?;
            ops::i32_store(vm, 0, l287, 4u32, l286)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l4, l287, l6, host)?;
            l288 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l288, 0u32)?;
            'blk_25: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l288, 8u32)?;
                    l289 = s_i32_0;
                    l290 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l291 = s_i32_0;
                    ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                    ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                    l292 = l291;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l293 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                    ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                    l294 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l295 = s_i32_0;
                    ops::i32_store(vm, 0, l295, 0u32, ops::i32_add(l295, 16i32))?;
                    ops::i32_store(vm, 0, l295, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l295, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l295, 12u32, 1i32)?;
                    l296 = l295;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l297 = s_i32_0;
                    ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
                    ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
                    l298 = l297;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l299 = s_i32_0;
                    ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
                    ops::i32_store(vm, 0, l299, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l299, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
                    l300 = l299;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l301 = s_i32_0;
                    ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
                    ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
                    l302 = l301;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l303 = s_i32_0;
                    ops::i32_store(vm, 0, l303, 0u32, l296)?;
                    ops::i32_store(vm, 0, l303, 4u32, l298)?;
                    ops::i32_store(vm, 0, l303, 8u32, l300)?;
                    ops::i32_store(vm, 0, l303, 12u32, l302)?;
                    l304 = l303;
                    l305 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l306 = s_i32_0;
                    ops::i32_store(vm, 0, l306, 0u32, l292)?;
                    ops::i32_store(vm, 0, l306, 4u32, l294)?;
                    ops::i32_store(vm, 0, l306, 8u32, l304)?;
                    ops::i64_store(vm, 0, l306, 16u32, l305)?;
                    l307 = l306;
                    l308 = l289;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l309 = s_i32_0;
                    ops::i32_store(vm, 0, l309, 0u32, l290)?;
                    ops::i32_store(vm, 0, l309, 4u32, l307)?;
                    ops::i32_store(vm, 0, l309, 8u32, l308)?;
                    l310 = l309;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l310));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l288, 4u32)?;
                    l311 = s_i32_0;
                    s_i32_0 = l311;
                }
            }
            l312 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l312, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l0, s_i64_1, host)?;
            l313 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l313, 0u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l314 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l315 = s_i32_0;
                    ops::i32_store(vm, 0, l315, 0u32, l314)?;
                    let __t17 = l315;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 14usize, __t17);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l313, 4u32)?;
                    l316 = s_i32_0;
                    s_i32_0 = l316;
                }
            }
            l317 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
            'blk_27: {
                if ops::i32_eq(l2, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l318 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l312, 0u32)?;
                    l319 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l317, 4u32)?;
                    l320 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l321 = s_i32_0;
                    ops::i32_store(vm, 0, l321, 0u32, ops::i32_add(l321, 16i32))?;
                    ops::i32_store(vm, 0, l321, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l321, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l321, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l321, 16u32, l318)?;
                    ops::i32_store(vm, 0, l321, 20u32, l319)?;
                    ops::i32_store(vm, 0, l321, 24u32, l320)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l321, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i64_3 = ops::i64_load(vm, 0, l317, 8u32)?;
                    let __t18 = s_i32_0;
                    let __t19 = s_i32_1;
                    let __t20 = l4;
                    let __t21 = s_i64_3;
                    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t18, __t19, __t20, __t21);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l317, 8u32)?;
            l322 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l323 = s_i32_3;
            ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
            ops::i32_store(vm, 0, l323, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l323, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
            l324 = l323;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l325 = s_i32_3;
            ops::i32_store8(vm, 0, l325, 0u32, l322)?;
            ops::i32_store(vm, 0, l325, 4u32, l324)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l4, l325, l6, host)?;
            l326 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l326, 0u32)?;
            'blk_28: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l326, 8u32)?;
                    l327 = s_i32_0;
                    l328 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l329 = s_i32_0;
                    ops::i32_store(vm, 0, l329, 0u32, ops::i32_add(l329, 16i32))?;
                    ops::i32_store(vm, 0, l329, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l329, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l329, 12u32, 1i32)?;
                    l330 = l329;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l331 = s_i32_0;
                    ops::i32_store(vm, 0, l331, 0u32, ops::i32_add(l331, 16i32))?;
                    ops::i32_store(vm, 0, l331, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l331, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l331, 12u32, 1i32)?;
                    l332 = l331;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l333 = s_i32_0;
                    ops::i32_store(vm, 0, l333, 0u32, ops::i32_add(l333, 16i32))?;
                    ops::i32_store(vm, 0, l333, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l333, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l333, 12u32, 1i32)?;
                    l334 = l333;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l335 = s_i32_0;
                    ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
                    ops::i32_store(vm, 0, l335, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l335, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
                    l336 = l335;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l337 = s_i32_0;
                    ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
                    ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
                    l338 = l337;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l339 = s_i32_0;
                    ops::i32_store(vm, 0, l339, 0u32, ops::i32_add(l339, 16i32))?;
                    ops::i32_store(vm, 0, l339, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l339, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l339, 12u32, 1i32)?;
                    l340 = l339;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l341 = s_i32_0;
                    ops::i32_store(vm, 0, l341, 0u32, l334)?;
                    ops::i32_store(vm, 0, l341, 4u32, l336)?;
                    ops::i32_store(vm, 0, l341, 8u32, l338)?;
                    ops::i32_store(vm, 0, l341, 12u32, l340)?;
                    l342 = l341;
                    l343 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l344 = s_i32_0;
                    ops::i32_store(vm, 0, l344, 0u32, l330)?;
                    ops::i32_store(vm, 0, l344, 4u32, l332)?;
                    ops::i32_store(vm, 0, l344, 8u32, l342)?;
                    ops::i64_store(vm, 0, l344, 16u32, l343)?;
                    l345 = l344;
                    l346 = l327;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l347 = s_i32_0;
                    ops::i32_store(vm, 0, l347, 0u32, l328)?;
                    ops::i32_store(vm, 0, l347, 4u32, l345)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l347, 8u32, l346)?;
                    l348 = l347;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l348));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l326, 4u32)?;
                    l349 = s_i32_0;
                    s_i32_0 = l349;
                }
            }
            l350 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l351 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l312, 0u32)?;
            l352 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l317, 4u32)?;
            l353 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
            l354 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l355 = s_i32_0;
            ops::i32_store(vm, 0, l355, 0u32, ops::i32_add(l355, 16i32))?;
            ops::i32_store(vm, 0, l355, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l355, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l355, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l355, 16u32, l351)?;
            ops::i32_store(vm, 0, l355, 20u32, l352)?;
            ops::i32_store(vm, 0, l355, 24u32, l353)?;
            ops::i32_store(vm, 0, l355, 28u32, l354)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l355, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l312, 4u32)?;
            s_i64_3 = ops::i64_load(vm, 0, l350, 16u32)?;
            let __t22 = s_i32_0;
            let __t23 = s_i32_1;
            let __t24 = l4;
            let __t25 = s_i64_3;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 8usize, __t22, __t23, __t24, __t25);
        } else {
        }
    }
    let __t26 = l0;
    let __t27 = l2;
    let __t28 = l3;
    let __t29 = l4;
    let __t30 = l5;
    let __t31 = l6;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_i32_ret_i32(c_map, 18usize, __t26, __t27, __t28, __t29, __t30, __t31);
    }

    #[inline(never)]
    pub fn f_933676cd529b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_933676cd529b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1c1d8478998f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l3, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l7 = s_i32_0;
            l8 = ops::i64_add(l2, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l4)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l14)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l12)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            s_i32_0 = l20;
        }
    }
    l21 = s_i32_0;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_cf19a25e4ce5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_eq(l3, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l3, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 3usize, __t0, __t1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            l4 = ops::i64_add(l1, 2i64);
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l4));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i64_0 = ops::i64_add(l1, 3i64);
                } else {
                    s_i64_0 = ops::i64_add(l1, 2i64);
                }
            }
            l5 = s_i64_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l5));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l3, s_i32_1);
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_12: {
                        if ops::i32_eq(l3, s_i32_1) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        }
                    }
                }
            }
            l6 = s_i32_0;
            l7 = ops::i64_add(l1, 1i64);
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
                    l8 = s_i32_0;
                    'blk_15: {
                        if ops::i32_eq(l8, l6) != 0 {
                            l9 = ops::i64_add(l7, 1i64);
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l9));
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_16: {
                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                    l7 = ops::i64_add(l7, 2i64);
                                } else {
                                    l7 = ops::i64_add(l7, 1i64);
                                }
                            }
                        }
                    }
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l10 = l2;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l10));
        } else {
        }
    }
    l11 = ops::i64_add(l1, 1i64);
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l11));
    }

    #[inline(never)]
    pub fn f_cf19a25e4ce5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_cf19a25e4ce5_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7a4ee9c89821(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
        } else {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l4)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(l12);
        }
    }
    l13 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l16)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            l24 = l23;
            return Ok(l24);
        }
    }
    l25 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l25, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l27 = s_i32_0;
            s_i32_0 = l27;
        } else {
            l28 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l30)?;
            ops::i32_store(vm, 0, l33, 4u32, l32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l28)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            return Ok(l36);
        }
    }
    l37 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
    l38 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l39 = s_i32_0;
    l40 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l38, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = ops::i32_eqz(l40);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l38, host)?;
            l38 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l38, host)?;
            l41 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l41, s_i32_1) != 0 {
                    l40 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l41, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l38, 1i64), host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = l43;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                                    l44 = s_i32_0;
                                    l45 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                    l49 = l48;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l50 = s_i32_0;
                                    ops::i32_store(vm, 0, l50, 0u32, l47)?;
                                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                                    l51 = l50;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store8(vm, 0, l52, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                    l53 = l52;
                                    return Ok(l53);
                                }
                            }
                            l54 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l54, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
                            l55 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = l56;
                                } else {
                                    l57 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                    l61 = l60;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store(vm, 0, l62, 0u32, l59)?;
                                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                                    l63 = l62;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store8(vm, 0, l64, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l64, 4u32, l63)?;
                                    l65 = l64;
                                    return Ok(l65);
                                }
                            }
                            l66 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l66, 0u32)?;
                            l67 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l54, 0u32)?;
                            l68 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, l67)?;
                            ops::i32_store(vm, 0, l69, 4u32, l68)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l39, l69, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l66, 8u32)?;
                            l38 = s_i64_0;
                        } else {
                            l70 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            l72 = l71;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, l72)?;
                            ops::i32_store(vm, 0, l75, 4u32, l74)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l70)?;
                            ops::i32_store(vm, 0, l77, 4u32, l76)?;
                            l78 = l77;
                            return Ok(l78);
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l79 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l39, host)?;
    l81 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l80)?;
    ops::i32_store(vm, 0, l82, 4u32, l81)?;
    l83 = l82;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l84 = s_i32_0;
    ops::i32_store8(vm, 0, l84, 0u32, l79)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l84, 4u32, l83)?;
    l85 = l84;
    return Ok(l85);
    }

    #[inline(never)]
    pub fn f_0aa562a189d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l3)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l14)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l23 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l23, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
            l25 = s_i32_0;
            s_i32_0 = l25;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l26 = s_i32_0;
            l27 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l29)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l27)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            return Ok(l35);
        }
    }
    l36 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l36, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l40)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l38)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            l46 = l45;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
    l47 = s_i32_0;
    l48 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l51 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l51, 0u32, l49)?;
    ops::i32_store(vm, 0, l51, 4u32, l50)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l53 = s_i32_0;
    ops::i32_store8(vm, 0, l53, 0u32, l48)?;
    ops::i32_store(vm, 0, l53, 4u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_f228d1338aee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l3)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l14)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l23 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l23, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l27)?;
            ops::i32_store(vm, 0, l30, 4u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l25)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    l34 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l34, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = l36;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
            l37 = s_i32_0;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l40)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l38)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            l46 = l45;
            return Ok(l46);
        }
    }
    l47 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l47, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l51)?;
            ops::i32_store(vm, 0, l54, 4u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l49)?;
            ops::i32_store(vm, 0, l56, 4u32, l55)?;
            l57 = l56;
            return Ok(l57);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
    vm.deduct_1(host)?;
    l58 = s_i32_0;
    l59 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    l61 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, l60)?;
    ops::i32_store(vm, 0, l62, 4u32, l61)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l64 = s_i32_0;
    ops::i32_store8(vm, 0, l64, 0u32, l59)?;
    ops::i32_store(vm, 0, l64, 4u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_632372a3e702(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    'blk_4: {
                        if ops::i64_eq(l6, 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l7, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                    l10 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l10, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l6 = ops::i64_add(l6, 1i64);
                    l7 = ops::i64_add(l7, 1i64);
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            'blk_7: {
                                if ops::i64_gt_u(l6, 0i64) != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                            l7 = ops::i64_add(l7, 1i64);
                        } else {
                            'blk_8: {
                                if ops::i64_eq(l6, 0i64) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l7, host)?;
                                    l11 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                            l12 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l12, host)?;
                                        } else {
                                        }
                                    }
                                    l7 = ops::i64_add(l7, 1i64);
                                } else {
                                    'blk_11: {
                                        if ops::i64_eq(l6, 0i64) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l7, host)?;
                                            l13 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l14, host)?;
                                                } else {
                                                }
                                            }
                                            l7 = ops::i64_add(l7, 1i64);
                                        } else {
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l7, host)?;
                                            l7 = s_i64_0;
                                        }
                                    }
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l15)?;
    ops::i32_store(vm, 0, l20, 4u32, l16)?;
    ops::i32_store(vm, 0, l20, 8u32, l18)?;
    ops::i32_store(vm, 0, l20, 12u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_48e08ff36d7f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l8 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 16u32, l9)?;
            ops::i32_store(vm, 0, l12, 20u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l12, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            let __t1 = s_i32_0;
            let __t2 = s_i32_1;
            let __t3 = l2;
            let __t4 = ops::i64_add(l8, 1i64);
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 9usize, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l15)?;
            let __t5 = l16;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t5);
        }
    }
    l17 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 16u32, l18)?;
    ops::i32_store(vm, 0, l21, 20u32, l19)?;
    ops::i32_store(vm, 0, l21, 24u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l21, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l17, 8u32)?;
    let __t6 = s_i32_0;
    let __t7 = s_i32_1;
    let __t8 = l2;
    let __t9 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_48e08ff36d7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_48e08ff36d7f_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9bf9c0d2000f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l8 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l10)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_4: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l8 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l12 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, l12)?;
                    let __t1 = l13;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l8, host)?;
            l14 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l14, s_i32_1) != 0 {
                    l8 = ops::i64_add(l8, 1i64);
                    l10 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l14, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l8, l2, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                                    l16 = s_i32_0;
                                    l17 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                    l19 = l18;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l20 = s_i32_0;
                                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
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
                                    ops::i32_store(vm, 0, l30, 0u32, l23)?;
                                    ops::i32_store(vm, 0, l30, 4u32, l25)?;
                                    ops::i32_store(vm, 0, l30, 8u32, l27)?;
                                    ops::i32_store(vm, 0, l30, 12u32, l29)?;
                                    l31 = l30;
                                    l32 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l33 = s_i32_0;
                                    ops::i32_store(vm, 0, l33, 0u32, l19)?;
                                    ops::i32_store(vm, 0, l33, 4u32, l21)?;
                                    ops::i32_store(vm, 0, l33, 8u32, l31)?;
                                    ops::i64_store(vm, 0, l33, 16u32, l32)?;
                                    l34 = l33;
                                    l35 = l16;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i32_store(vm, 0, l36, 0u32, l17)?;
                                    ops::i32_store(vm, 0, l36, 4u32, l34)?;
                                    ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                    l38 = s_i32_0;
                                    s_i32_0 = l38;
                                }
                            }
                            l39 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
                            l8 = s_i64_0;
                        } else {
                            l40 = 11i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, l40)?;
                            let __t2 = l41;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l44 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l45 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l46, 16u32, l42)?;
    ops::i32_store(vm, 0, l46, 20u32, l43)?;
    ops::i32_store(vm, 0, l46, 24u32, l44)?;
    ops::i32_store(vm, 0, l46, 28u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l46, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    let __t3 = s_i32_0;
    let __t4 = s_i32_1;
    let __t5 = l2;
    let __t6 = l8;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 13usize, __t3, __t4, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_9bf9c0d2000f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9bf9c0d2000f_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4f59e7a403e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l6) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, l7)?;
                    let __t0 = l8;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    l6 = 0i32;
                } else {
                    l9 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l10 = s_i32_3;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l12 = s_i32_3;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l4, l2, l12, l3, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
                            l14 = s_i32_0;
                            l15 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                            l17 = l16;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l18 = s_i32_0;
                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                            l19 = l18;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                            l21 = l20;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                            l23 = l22;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                            l25 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                            l27 = l26;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l28 = s_i32_0;
                            ops::i32_store(vm, 0, l28, 0u32, l21)?;
                            ops::i32_store(vm, 0, l28, 4u32, l23)?;
                            ops::i32_store(vm, 0, l28, 8u32, l25)?;
                            ops::i32_store(vm, 0, l28, 12u32, l27)?;
                            l29 = l28;
                            l30 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l17)?;
                            ops::i32_store(vm, 0, l31, 4u32, l19)?;
                            ops::i32_store(vm, 0, l31, 8u32, l29)?;
                            ops::i64_store(vm, 0, l31, 16u32, l30)?;
                            l32 = l31;
                            l33 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, l15)?;
                            ops::i32_store(vm, 0, l34, 4u32, l32)?;
                            ops::i32_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                            l36 = s_i32_0;
                            s_i32_0 = l36;
                        }
                    }
                    l37 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
    l4 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
    l39 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l39, s_i32_1) != 0 {
            l4 = ops::i64_add(l4, 1i64);
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l39, s_i32_1) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                    l40 = 1i32;
                    l41 = l3;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l42 = s_i32_3;
                    ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l4, l2, l42, l3, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                            l44 = s_i32_0;
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            l47 = l46;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            l51 = l50;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            l53 = l52;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            l55 = l54;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l51)?;
                            ops::i32_store(vm, 0, l58, 4u32, l53)?;
                            ops::i32_store(vm, 0, l58, 8u32, l55)?;
                            ops::i32_store(vm, 0, l58, 12u32, l57)?;
                            l59 = l58;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, l47)?;
                            ops::i32_store(vm, 0, l61, 4u32, l49)?;
                            ops::i32_store(vm, 0, l61, 8u32, l59)?;
                            ops::i64_store(vm, 0, l61, 16u32, l60)?;
                            l62 = l61;
                            l63 = l44;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, l45)?;
                            ops::i32_store(vm, 0, l64, 4u32, l62)?;
                            ops::i32_store(vm, 0, l64, 8u32, l63)?;
                            l65 = l64;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = l66;
                        }
                    }
                    l67 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                    l38 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l67, 16u32)?;
                    l4 = s_i64_0;
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l68 = 15i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l68)?;
            vm.deduct_1(host)?;
            let __t1 = l69;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    l71 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l72 = s_i32_0;
    l73 = l38;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l75, 16u32, l70)?;
    ops::i32_store(vm, 0, l75, 20u32, l71)?;
    ops::i32_store(vm, 0, l75, 24u32, l72)?;
    ops::i32_store(vm, 0, l75, 28u32, l73)?;
    ops::i32_store(vm, 0, l75, 32u32, l74)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l75, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    let __t2 = s_i32_0;
    let __t3 = s_i32_1;
    let __t4 = l2;
    let __t5 = ops::i64_add(l4, 1i64);
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t2, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_4f59e7a403e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4f59e7a403e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9615fc5e2d0e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l23: i32 = 0i32;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            let __t0 = l5;
            let __t1 = s_i32_1;
            let __t2 = l2;
            let __t3 = l1;
            return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 6usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    l6 = ops::i64_add(l4, 1i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l6, host)?;
            l6 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l9 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, l9)?;
                    let __t4 = l10;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t4);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l11, s_i32_1) != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                    l8 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l11, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, l0, l6, l2, l3, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                                    l13 = s_i32_0;
                                    l14 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l15 = s_i32_0;
                                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                                    l16 = l15;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                    l18 = l17;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                    l20 = l19;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    l22 = l21;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    l24 = l23;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                    l26 = l25;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store(vm, 0, l27, 0u32, l20)?;
                                    ops::i32_store(vm, 0, l27, 4u32, l22)?;
                                    ops::i32_store(vm, 0, l27, 8u32, l24)?;
                                    ops::i32_store(vm, 0, l27, 12u32, l26)?;
                                    l28 = l27;
                                    l29 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                                    l30 = s_i32_0;
                                    ops::i32_store(vm, 0, l30, 0u32, l16)?;
                                    ops::i32_store(vm, 0, l30, 4u32, l18)?;
                                    ops::i32_store(vm, 0, l30, 8u32, l28)?;
                                    ops::i64_store(vm, 0, l30, 16u32, l29)?;
                                    l31 = l30;
                                    l32 = l13;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l33 = s_i32_0;
                                    ops::i32_store(vm, 0, l33, 0u32, l14)?;
                                    ops::i32_store(vm, 0, l33, 4u32, l31)?;
                                    ops::i32_store(vm, 0, l33, 8u32, l32)?;
                                    l34 = l33;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l34));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                                    l35 = s_i32_0;
                                    s_i32_0 = l35;
                                }
                            }
                            l36 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l36, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l36, 16u32)?;
                            l6 = s_i64_0;
                        } else {
                            l37 = 11i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, l37)?;
                            let __t5 = l38;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t5);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l40 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l42, 16u32, l39)?;
    ops::i32_store(vm, 0, l42, 20u32, l40)?;
    ops::i32_store(vm, 0, l42, 24u32, l41)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l42, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    let __t6 = s_i32_0;
    let __t7 = s_i32_1;
    let __t8 = l2;
    let __t9 = l6;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 6usize, __t6, __t7, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_9615fc5e2d0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9615fc5e2d0e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e4fa1f9d9c7b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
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
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = l9;
        } else {
            l10 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            let __t1 = l11;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l14 = s_i32_0;
            l15 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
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
            ops::i32_store(vm, 0, l28, 0u32, l21)?;
            ops::i32_store(vm, 0, l28, 4u32, l23)?;
            ops::i32_store(vm, 0, l28, 8u32, l25)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l17)?;
            ops::i32_store(vm, 0, l31, 4u32, l19)?;
            ops::i32_store(vm, 0, l31, 8u32, l29)?;
            ops::i64_store(vm, 0, l31, 16u32, l30)?;
            l32 = l31;
            l33 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l15)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = l36;
        }
    }
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l38 = 13i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l38)?;
            let __t2 = l39;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l41 = s_i32_0;
            s_i32_0 = l41;
        } else {
            l42 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l42)?;
            let __t3 = l43;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
        }
    }
    l44 = s_i32_0;
    vm.deduct_1(host)?;
    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
    l45 = s_i64_0;
    l46 = l2;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l47 = s_i32_0;
    l48 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l48) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l45, host)?;
            l45 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l45, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l48 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l45, 1i64), host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    'blk_9: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l50 = s_i32_0;
                            l51 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            l53 = l52;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            l55 = l54;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            l63 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, l57)?;
                            ops::i32_store(vm, 0, l64, 4u32, l59)?;
                            ops::i32_store(vm, 0, l64, 8u32, l61)?;
                            ops::i32_store(vm, 0, l64, 12u32, l63)?;
                            l65 = l64;
                            l66 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, l53)?;
                            ops::i32_store(vm, 0, l67, 4u32, l55)?;
                            ops::i32_store(vm, 0, l67, 8u32, l65)?;
                            ops::i64_store(vm, 0, l67, 16u32, l66)?;
                            l68 = l67;
                            l69 = l50;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l51)?;
                            ops::i32_store(vm, 0, l70, 4u32, l68)?;
                            ops::i32_store(vm, 0, l70, 8u32, l69)?;
                            l71 = l70;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                            l72 = s_i32_0;
                            s_i32_0 = l72;
                        }
                    }
                    l73 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l74 = 13i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, l74)?;
                            let __t4 = l75;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t4);
                        } else {
                        }
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l73, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                            l77 = s_i32_0;
                            s_i32_0 = l77;
                        } else {
                            l78 = 12i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, l78)?;
                            let __t5 = l79;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t5);
                        }
                    }
                    l80 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l80, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l73, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l46, s_i32_1, s_i32_2, host)?;
                    l46 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
                    l81 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l73, 0u32)?;
                    l82 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l80, 4u32)?;
                    l83 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_1;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l84, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l84, 16u32, l81)?;
                    ops::i32_store(vm, 0, l84, 20u32, l82)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l84, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l47, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l80, 8u32)?;
                    l45 = s_i64_0;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_3 = ops::i32_load(vm, 0, l37, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 15usize, l0, l45, l2, s_i32_3, host)?;
    l85 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
    'blk_12: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
            l86 = s_i32_0;
            l87 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            l89 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, l93)?;
            ops::i32_store(vm, 0, l100, 4u32, l95)?;
            ops::i32_store(vm, 0, l100, 8u32, l97)?;
            ops::i32_store(vm, 0, l100, 12u32, l99)?;
            l101 = l100;
            l102 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, l89)?;
            ops::i32_store(vm, 0, l103, 4u32, l91)?;
            ops::i32_store(vm, 0, l103, 8u32, l101)?;
            ops::i64_store(vm, 0, l103, 16u32, l102)?;
            l104 = l103;
            l105 = l86;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l87)?;
            ops::i32_store(vm, 0, l106, 4u32, l104)?;
            ops::i32_store(vm, 0, l106, 8u32, l105)?;
            l107 = l106;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l107));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
            l108 = s_i32_0;
            s_i32_0 = l108;
        }
    }
    l109 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l109, 16u32)?;
    l110 = 1i32;
    s_i32_3 = ops::i32_load(vm, 0, l37, 0u32)?;
    l111 = s_i32_3;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l112 = s_i32_3;
    ops::i32_store8(vm, 0, l112, 0u32, l110)?;
    ops::i32_store(vm, 0, l112, 4u32, l111)?;
    s_i32_4 = ops::i32_load(vm, 0, l37, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, l46, l112, s_i32_4, host)?;
    l113 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
    'blk_13: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
            l114 = s_i32_0;
            l115 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            l117 = l116;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l118 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            l123 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            l127 = l126;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store(vm, 0, l128, 0u32, l121)?;
            ops::i32_store(vm, 0, l128, 4u32, l123)?;
            ops::i32_store(vm, 0, l128, 8u32, l125)?;
            ops::i32_store(vm, 0, l128, 12u32, l127)?;
            l129 = l128;
            l130 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l131 = s_i32_0;
            ops::i32_store(vm, 0, l131, 0u32, l117)?;
            ops::i32_store(vm, 0, l131, 4u32, l119)?;
            ops::i32_store(vm, 0, l131, 8u32, l129)?;
            ops::i64_store(vm, 0, l131, 16u32, l130)?;
            l132 = l131;
            l133 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, l115)?;
            ops::i32_store(vm, 0, l134, 4u32, l132)?;
            ops::i32_store(vm, 0, l134, 8u32, l133)?;
            l135 = l134;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l135));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l113, 4u32)?;
            l136 = s_i32_0;
            s_i32_0 = l136;
        }
    }
    l137 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l137, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, s_i64_1, host)?;
    l138 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l138, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    'blk_14: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l139 = 15i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, l139)?;
            let __t6 = l140;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t6);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l141 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l142 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l143 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    l144 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
    l145 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l47, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
    l147 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l137, 0u32)?;
    l148 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l149 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
    l150 = s_i32_0;
    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
    ops::i32_store(vm, 0, l150, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l150, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l150, 16u32, l141)?;
    ops::i32_store(vm, 0, l150, 20u32, l142)?;
    ops::i32_store(vm, 0, l150, 24u32, l143)?;
    ops::i32_store(vm, 0, l150, 28u32, l144)?;
    ops::i32_store(vm, 0, l150, 32u32, l145)?;
    ops::i32_store(vm, 0, l150, 36u32, l146)?;
    ops::i32_store(vm, 0, l150, 40u32, l147)?;
    ops::i32_store(vm, 0, l150, 44u32, l148)?;
    ops::i32_store(vm, 0, l150, 48u32, l149)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l150, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    let __t7 = s_i32_0;
    let __t8 = s_i32_1;
    let __t9 = l2;
    let __t10 = ops::i64_add(l138, 1i64);
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 18usize, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_e4fa1f9d9c7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e4fa1f9d9c7b_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9aca1ad3d626_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = l9;
        } else {
            l10 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            let __t1 = l11;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l15)?;
            let __t2 = l16;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        }
    }
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l20)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l18, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l18 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_ge_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l22 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l22)?;
                    let __t3 = l23;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l18, host)?;
            l24 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l24, s_i32_1) != 0 {
                    l18 = ops::i64_add(l18, 1i64);
                    l20 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l24, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l18, 1i64), host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                            'blk_10: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    l26 = s_i32_0;
                                    l27 = 1i32;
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
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                    l39 = l38;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, l33)?;
                                    ops::i32_store(vm, 0, l40, 4u32, l35)?;
                                    ops::i32_store(vm, 0, l40, 8u32, l37)?;
                                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                                    l41 = l40;
                                    l42 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l43, 4u32, l31)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l41)?;
                                    ops::i64_store(vm, 0, l43, 16u32, l42)?;
                                    l44 = l43;
                                    l45 = l26;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, l27)?;
                                    ops::i32_store(vm, 0, l46, 4u32, l44)?;
                                    ops::i32_store(vm, 0, l46, 8u32, l45)?;
                                    l47 = l46;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l47));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                                    l48 = s_i32_0;
                                    s_i32_0 = l48;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l50 = 13i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i32_store(vm, 0, l51, 0u32, l50)?;
                                    let __t4 = l51;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t4);
                                } else {
                                }
                            }
                            s_i64_1 = ops::i64_load(vm, 0, l49, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
                            l52 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = l53;
                                } else {
                                    l54 = 12i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, l54)?;
                                    let __t5 = l55;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t5);
                                }
                            }
                            l56 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
                            l57 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l58 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l56, 4u32)?;
                            l59 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l60 = s_i32_1;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l60, 16u32, l57)?;
                            ops::i32_store(vm, 0, l60, 20u32, l58)?;
                            ops::i32_store(vm, 0, l60, 24u32, l59)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l60, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
                            l18 = s_i64_0;
                        } else {
                            l61 = 11i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, l61)?;
                            let __t6 = l62;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t6);
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l19, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
    l67 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l68 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l69 = s_i32_0;
    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
    ops::i32_store(vm, 0, l69, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l69, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l69, 16u32, l63)?;
    ops::i32_store(vm, 0, l69, 20u32, l64)?;
    ops::i32_store(vm, 0, l69, 24u32, l65)?;
    ops::i32_store(vm, 0, l69, 28u32, l66)?;
    ops::i32_store(vm, 0, l69, 32u32, l67)?;
    ops::i32_store(vm, 0, l69, 36u32, l68)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l69, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    let __t7 = s_i32_0;
    let __t8 = s_i32_1;
    let __t9 = l2;
    let __t10 = l18;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 15usize, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_9aca1ad3d626(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9aca1ad3d626_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_aba97f8548ff_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = l9;
        } else {
            l10 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            let __t1 = l11;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l15)?;
            let __t2 = l16;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        }
    }
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l20)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l18, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l18 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_ge_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l22 = 15i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l22)?;
                    let __t3 = l23;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l18, host)?;
            l24 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l24, s_i32_1) != 0 {
                    l18 = ops::i64_add(l18, 1i64);
                    l20 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l24, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l0, ops::i64_add(l18, 1i64), host)?;
                            l25 = s_i64_0;
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                            l26 = s_i32_0;
                            l27 = ops::i64_add(l25, 1i64);
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l25, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l25, host)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    'blk_11: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                                            l29 = s_i32_0;
                                            l30 = 1i32;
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
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                            l42 = l41;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l43 = s_i32_0;
                                            ops::i32_store(vm, 0, l43, 0u32, l36)?;
                                            ops::i32_store(vm, 0, l43, 4u32, l38)?;
                                            ops::i32_store(vm, 0, l43, 8u32, l40)?;
                                            ops::i32_store(vm, 0, l43, 12u32, l42)?;
                                            l44 = l43;
                                            l45 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                            l46 = s_i32_0;
                                            ops::i32_store(vm, 0, l46, 0u32, l32)?;
                                            ops::i32_store(vm, 0, l46, 4u32, l34)?;
                                            ops::i32_store(vm, 0, l46, 8u32, l44)?;
                                            ops::i64_store(vm, 0, l46, 16u32, l45)?;
                                            l47 = l46;
                                            l48 = l29;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l49 = s_i32_0;
                                            ops::i32_store(vm, 0, l49, 0u32, l30)?;
                                            ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                            ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                            l50 = l49;
                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                            l51 = s_i32_0;
                                            s_i32_0 = l51;
                                        }
                                    }
                                    l52 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l53 = 13i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l54 = s_i32_0;
                                            ops::i32_store(vm, 0, l54, 0u32, l53)?;
                                            let __t4 = l54;
                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t4);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                                    l26 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l52, 8u32)?;
                                    l27 = s_i64_0;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l27, host)?;
                            l55 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = l56;
                                } else {
                                    l57 = 12i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, l57)?;
                                    let __t5 = l58;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t5);
                                }
                            }
                            l59 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
                            l60 = s_i32_1;
                            l61 = l26;
                            s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
                            l62 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l63 = s_i32_1;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l63, 16u32, l60)?;
                            ops::i32_store(vm, 0, l63, 20u32, l61)?;
                            ops::i32_store(vm, 0, l63, 24u32, l62)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l63, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                            l18 = s_i64_0;
                        } else {
                            l64 = 11i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, l64)?;
                            let __t6 = l65;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t6);
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l66 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l69 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l19, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
    l70 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l71 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l72, 16u32, l66)?;
    ops::i32_store(vm, 0, l72, 20u32, l67)?;
    ops::i32_store(vm, 0, l72, 24u32, l68)?;
    ops::i32_store(vm, 0, l72, 28u32, l69)?;
    ops::i32_store(vm, 0, l72, 32u32, l70)?;
    ops::i32_store(vm, 0, l72, 36u32, l71)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l72, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    let __t7 = s_i32_0;
    let __t8 = s_i32_1;
    let __t9 = l2;
    let __t10 = l18;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 16usize, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_aba97f8548ff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aba97f8548ff_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5cf85e9c77f3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = l9;
        } else {
            l10 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            let __t1 = l11;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    l12 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l15)?;
            let __t2 = l16;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        }
    }
    l17 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l17, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l19 = s_i32_0;
            l20 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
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
            ops::i32_store(vm, 0, l33, 0u32, l26)?;
            ops::i32_store(vm, 0, l33, 4u32, l28)?;
            ops::i32_store(vm, 0, l33, 8u32, l30)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            l35 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l22)?;
            ops::i32_store(vm, 0, l36, 4u32, l24)?;
            ops::i32_store(vm, 0, l36, 8u32, l34)?;
            ops::i64_store(vm, 0, l36, 16u32, l35)?;
            l37 = l36;
            l38 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l20)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l41 = s_i32_0;
            s_i32_0 = l41;
        }
    }
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l43 = 13i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l43)?;
            let __t3 = l44;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t3);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l46 = s_i32_0;
            s_i32_0 = l46;
        } else {
            l47 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l47)?;
            let __t4 = l48;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t4);
        }
    }
    l49 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
    l55 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l56, 16u32, l50)?;
    ops::i32_store(vm, 0, l56, 20u32, l51)?;
    ops::i32_store(vm, 0, l56, 24u32, l52)?;
    ops::i32_store(vm, 0, l56, 28u32, l53)?;
    ops::i32_store(vm, 0, l56, 32u32, l54)?;
    ops::i32_store(vm, 0, l56, 36u32, l55)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l56, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    s_i64_3 = ops::i64_load(vm, 0, l49, 8u32)?;
    let __t5 = s_i32_0;
    let __t6 = s_i32_1;
    let __t7 = l2;
    let __t8 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 9usize, __t5, __t6, __t7, __t8);
    }

    #[inline(never)]
    pub fn f_5cf85e9c77f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5cf85e9c77f3_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1bab1d5ed4b1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l2, 1i64), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = l5;
        } else {
            l6 = 11i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l6)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        }
    }
    l8 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l10 = s_i32_0;
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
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
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store(vm, 0, l24, 4u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l21)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l13)?;
            ops::i32_store(vm, 0, l27, 4u32, l15)?;
            ops::i32_store(vm, 0, l27, 8u32, l25)?;
            ops::i64_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            l29 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l11)?;
            ops::i32_store(vm, 0, l30, 4u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l32 = s_i32_0;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = l35;
        } else {
            l36 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l36)?;
            let __t1 = l37;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            s_i32_0 = l42;
        } else {
            l43 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l43)?;
            ops::i32_store(vm, 0, l45, 4u32, l44)?;
            s_i32_0 = l45;
        }
    }
    l46 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
    s_i32_4 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_4, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, l3, l46, s_i32_4, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    vm.deduct_1(host)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
            l48 = s_i32_0;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l55)?;
            ops::i32_store(vm, 0, l62, 4u32, l57)?;
            ops::i32_store(vm, 0, l62, 8u32, l59)?;
            ops::i32_store(vm, 0, l62, 12u32, l61)?;
            l63 = l62;
            l64 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, l51)?;
            ops::i32_store(vm, 0, l65, 4u32, l53)?;
            ops::i32_store(vm, 0, l65, 8u32, l63)?;
            ops::i64_store(vm, 0, l65, 16u32, l64)?;
            l66 = l65;
            l67 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l49)?;
            ops::i32_store(vm, 0, l68, 4u32, l66)?;
            ops::i32_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l69));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l70 = s_i32_0;
            s_i32_0 = l70;
        }
    }
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
        }
    }
    l72 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l72, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l73 = 17i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l73)?;
            let __t2 = l74;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
        }
    }
    l75 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l75, host)?;
    l76 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l77 = s_i32_0;
    l78 = l72;
    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l71, 0u32)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l81, 16u32, l76)?;
    ops::i32_store(vm, 0, l81, 20u32, l77)?;
    ops::i32_store(vm, 0, l81, 24u32, l78)?;
    ops::i32_store(vm, 0, l81, 28u32, l79)?;
    ops::i32_store(vm, 0, l81, 32u32, l80)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l81, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    s_i32_3 = ops::i32_load(vm, 0, l38, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_3, l72, host)?;
    vm.deduct_1(host)?;
    s_i64_3 = ops::i64_load(vm, 0, l71, 16u32)?;
    let __t3 = s_i32_0;
    let __t4 = s_i32_1;
    let __t5 = s_i32_2;
    let __t6 = s_i64_3;
    return dispatch.tail_step_p_i32_i32_i32_i64_ret_i32(c_map, 12usize, __t3, __t4, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_1bab1d5ed4b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1bab1d5ed4b1_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5f62dba4608c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            let __t3 = l0;
            let __t4 = l1;
            let __t5 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t3, __t4, __t5);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            let __t6 = l0;
            let __t7 = l1;
            let __t8 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t6, __t7, __t8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            let __t9 = l0;
            let __t10 = l1;
            let __t11 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l3, s_i32_1);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            let __t12 = l0;
            let __t13 = l3;
            let __t14 = l1;
            let __t15 = l2;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t12, __t13, __t14, __t15);
        } else {
        }
    }
    l4 = 16i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l4)?;
    let __t16 = l5;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 9usize, __t16);
    }

    #[inline(never)]
    pub fn f_5f62dba4608c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5f62dba4608c_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
