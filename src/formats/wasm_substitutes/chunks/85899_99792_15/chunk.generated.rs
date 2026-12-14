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
    pub fn f_b4fe935b5813(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
            l4 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l4)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    l14 = 1114112i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l16, host)?;
    l17 = s_i32_0;
    l18 = 1114367i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l20, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l21 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l21, l3) != 0 {
                    l22 = 0i32;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l22)?;
                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                    l31 = l30;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l31);
                } else {
                }
            }
            l32 = 1i32;
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l21, l35, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l36 = s_i32_0;
            l37 = ops::i64_add(l21, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l32)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l41);
        } else {
        }
    }
    l42 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
    l43 = s_i32_0;
    l44 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l42)?;
    ops::i32_store(vm, 0, l47, 4u32, l46)?;
    l48 = l47;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_367c27ea6383_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l5, host)?;
            l6 = 1114428i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            l10 = 0i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l9)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    l19 = l0;
    l20 = l1;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l19;
    let __t1 = l20;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_367c27ea6383(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_367c27ea6383_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ac53e25ffe97(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    l5 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = ops::i64_gt_u(l5, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l4, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l10, 2576i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l10, 2577i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l10, 2674i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l10, 2675i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l10, 262i32) != 0 {
                    l11 = 1114374i64;
                    l12 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_2;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = 1114375i64;
                    l15 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_3;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l13, l16, host)?;
                    l4 = s_i64_0;
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, 2672i32) != 0 {
                    l17 = 1114422i64;
                    l18 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_2;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    l20 = 1114423i64;
                    l21 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_3;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l4, 1i64), l19, l22, host)?;
                    l4 = s_i64_0;
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l10, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 2679i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_13: {
                        if ops::i64_lt_u(l4, l3) != 0 {
                            l23 = 1114112i64;
                            l24 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l25 = s_i32_2;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l25, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_14: {
                                if ops::i32_eq(s_i32_0, 270i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
                                    l26 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                            l28 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            l5 = ops::i64_sub(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l29 = l4;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_14c7cd7a1b64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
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
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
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
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l10, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l10, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l10, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    'blk_9: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, 203i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_11;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l14, 204i32) != 0 {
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
                if ops::i32_eq(l10, 270i32) != 0 {
                    l15 = 1114382i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114383i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l5, l17, l20, host)?;
                    l5 = s_i64_0;
                    'blk_15: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l10, 260i32) != 0 {
                    l21 = 1114372i64;
                    l22 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_2;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = 1114373i64;
                    l25 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_3;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l5, l23, l26, host)?;
                    l5 = s_i64_0;
                    'blk_17: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_18: {
                if ops::i32_eq(l10, 2211i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l5, 1i64), host)?;
                    l5 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l27 = 1114112i64;
                            l28 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_2;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l29, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l30 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l30, 2240i32) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    'blk_21: {
                                        if ops::i32_ne(l30, 270i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
                                            l31 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                                                    l32 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                    l33 = 1116354i64;
                                                    l34 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l35 = s_i32_1;
                                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l35, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                            l36 = 1114711i64;
                                                            l37 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l38 = s_i32_1;
                                                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l38, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                            vm.deduct_1(host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l32, 8u32)?;
                                                    l5 = s_i64_0;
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
                    vm.deduct_1(host)?;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_25: {
                if ops::i32_eq(l10, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_26: {
                        if ops::i32_eq(l10, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l10, 2219i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_28: {
                                        if ops::i32_eq(l10, 2227i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_29: {
                                                if ops::i32_eq(l10, 2233i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l10, 2197i32);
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
            'blk_30: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l39 = 1114112i64;
                            l40 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_2;
                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l41, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    l43 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                    l5 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_34: {
                if ops::i32_eq(l10, 2202i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l44 = 1114112i64;
                            vm.deduct_1(host)?;
                            l45 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l46 = s_i32_2;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l46, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    l47 = l5;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l47, host)?;
                                    l48 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_14c7cd7a1b64(vm, dispatch, g_map, c_map, l0, l47, l48, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l49 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, l49, host)?;
                                    l5 = l48;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l5, l2) != 0 {
                                    l50 = 1114112i64;
                                    l51 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l52 = s_i32_2;
                                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l52, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                            l54 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l54, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l54, 8u32)?;
                                            l5 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            vm.deduct_1(host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l55 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_ff22f5c8fd4d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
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
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l3, l4) != 0 {
            l5 = 0i32;
            l6 = 0i32;
            l7 = 2i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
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
            l16 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l5)?;
            ops::i32_store8(vm, 0, l17, 1u32, l6)?;
            ops::i32_store8(vm, 0, l17, 2u32, l7)?;
            ops::i32_store(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l13)?;
            ops::i32_store(vm, 0, l17, 12u32, l15)?;
            ops::i64_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l21, host)?;
    l22 = s_i32_0;
    l23 = 0i32;
    l24 = 0i32;
    l25 = 2i32;
    l27 = 0i64;
    l28 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l26 = l29;
    l30 = 0i32;
    l31 = l3;
    l32 = 1116311i64;
    l33 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_1;
    ops::i64_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l34, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l35 = 1116312i64;
            l36 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l37, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l38 = 1116312i64;
            l39 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_1;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l40, host)?;
            l23 = s_i32_0;
            l25 = 1i32;
            l41 = ops::i64_add(l3, 1i64);
            'blk_4: {
                if ops::i64_lt_u(l41, l4) != 0 {
                    l42 = 1114112i64;
                    l43 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_2;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l41, l44, host)?;
                    l45 = 1114428i64;
                    l46 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_1;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l47, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l41, host)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l50 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eqz(l48) != 0 {
                            vm.deduct_1(host)?;
                            l30 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l26 = s_i32_0;
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                    l41 = s_i64_0;
                } else {
                    l51 = 0i32;
                    l52 = 0i32;
                    l53 = 2i32;
                    vm.deduct_1(host)?;
                    l54 = 0i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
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
                    l62 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l63, 1u32, l52)?;
                    ops::i32_store8(vm, 0, l63, 2u32, l53)?;
                    ops::i32_store(vm, 0, l63, 4u32, l57)?;
                    ops::i32_store(vm, 0, l63, 8u32, l59)?;
                    ops::i32_store(vm, 0, l63, 12u32, l61)?;
                    ops::i64_store(vm, 0, l63, 16u32, l62)?;
                    l64 = l63;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l64);
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l41, host)?;
            l41 = s_i64_0;
            'blk_7: {
                if ops::i64_ge_u(l41, l4) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l41, l67, host)?;
                    l68 = 1114382i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l70, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l71 = 0i32;
                    l72 = 0i32;
                    l73 = 2i32;
                    l74 = 0i64;
                    l75 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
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
                    l82 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store8(vm, 0, l83, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l83, 1u32, l72)?;
                    ops::i32_store8(vm, 0, l83, 2u32, l73)?;
                    ops::i32_store(vm, 0, l83, 4u32, l77)?;
                    ops::i32_store(vm, 0, l83, 8u32, l79)?;
                    ops::i32_store(vm, 0, l83, 12u32, l81)?;
                    ops::i64_store(vm, 0, l83, 16u32, l82)?;
                    l84 = l83;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l84);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l41, host)?;
            l85 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
            l41 = s_i64_0;
            l86 = 1i32;
            l87 = l23;
            l88 = l25;
            'blk_9: {
                if l30 != 0 {
                    s_i32_0 = l26;
                } else {
                    l89 = 0i64;
                    l90 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    s_i32_0 = l91;
                }
            }
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            l97 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l98 = s_i32_0;
            ops::i32_store8(vm, 0, l98, 0u32, l86)?;
            ops::i32_store8(vm, 0, l98, 1u32, l87)?;
            ops::i32_store8(vm, 0, l98, 2u32, l88)?;
            ops::i32_store(vm, 0, l98, 4u32, l92)?;
            ops::i32_store(vm, 0, l98, 8u32, l94)?;
            ops::i32_store(vm, 0, l98, 12u32, l96)?;
            ops::i64_store(vm, 0, l98, 16u32, l97)?;
            l99 = l98;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l99);
        } else {
        }
    }
    l100 = 1116315i64;
    l101 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l102 = s_i32_1;
    ops::i64_store(vm, 0, l102, 0u32, l100)?;
    ops::i64_store(vm, 0, l102, 8u32, l101)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l102, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l103 = 1116329i64;
            l104 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_1;
            ops::i64_store(vm, 0, l105, 0u32, l103)?;
            ops::i64_store(vm, 0, l105, 8u32, l104)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l105, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l106 = 1116335i64;
                    l107 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l108 = s_i32_1;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l108, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l109 = 1116336i64;
                            l110 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l111 = s_i32_1;
                            ops::i64_store(vm, 0, l111, 0u32, l109)?;
                            ops::i64_store(vm, 0, l111, 8u32, l110)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l111, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l112 = 1116342i64;
                                    l113 = 0i64;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l114 = s_i32_1;
                                    ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                    ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l114, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l115 = ops::i64_add(l3, 1i64);
            'blk_15: {
                if ops::i64_lt_u(l115, l4) != 0 {
                    l116 = 1114112i64;
                    l117 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_2;
                    ops::i64_store(vm, 0, l118, 0u32, l116)?;
                    ops::i64_store(vm, 0, l118, 8u32, l117)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l115, l118, host)?;
                    l119 = 1114629i64;
                    l120 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l121 = s_i32_1;
                    ops::i64_store(vm, 0, l121, 0u32, l119)?;
                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l121, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l23 = 1i32;
                        } else {
                        }
                    }
                    l115 = ops::i64_add(l115, 1i64);
                } else {
                }
            }
            l122 = 1116335i64;
            l123 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_1;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l124, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l115 = ops::i64_add(l115, 1i64);
                } else {
                }
            }
            l125 = 1116329i64;
            l126 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_1;
            ops::i64_store(vm, 0, l127, 0u32, l125)?;
            ops::i64_store(vm, 0, l127, 8u32, l126)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l127, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l128 = 1116335i64;
                    l129 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l130 = s_i32_1;
                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l130, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l131 = 1116336i64;
                            l132 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l133 = s_i32_1;
                            ops::i64_store(vm, 0, l133, 0u32, l131)?;
                            ops::i64_store(vm, 0, l133, 8u32, l132)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l133, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l134 = 1116342i64;
                                    l135 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l136 = s_i32_1;
                                    ops::i64_store(vm, 0, l136, 0u32, l134)?;
                                    ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, l136, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l25 = 0i32;
                } else {
                }
            }
            'blk_22: {
                if ops::i64_lt_u(l115, l4) != 0 {
                    l137 = 1114112i64;
                    l138 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l139 = s_i32_2;
                    ops::i64_store(vm, 0, l139, 0u32, l137)?;
                    ops::i64_store(vm, 0, l139, 8u32, l138)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l115, l139, host)?;
                    l140 = 1114428i64;
                    l141 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l142 = s_i32_1;
                    ops::i64_store(vm, 0, l142, 0u32, l140)?;
                    ops::i64_store(vm, 0, l142, 8u32, l141)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l142, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l143 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l115, host)?;
            l144 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l144, 4u32)?;
                    l145 = s_i32_0;
                    'blk_24: {
                        if ops::i32_eqz(l143) != 0 {
                            l30 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                            l26 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l145, 8u32)?;
                    l115 = s_i64_0;
                } else {
                }
            }
            l146 = 1i32;
            l147 = l23;
            l148 = l25;
            'blk_25: {
                if l30 != 0 {
                    s_i32_0 = l26;
                } else {
                    l149 = 0i64;
                    l150 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i64_store(vm, 0, l151, 0u32, l149)?;
                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                    s_i32_0 = l151;
                }
            }
            l152 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l153 = s_i32_0;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            l154 = l153;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l155 = s_i32_0;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            l156 = l155;
            l157 = l115;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l158 = s_i32_0;
            ops::i32_store8(vm, 0, l158, 0u32, l146)?;
            ops::i32_store8(vm, 0, l158, 1u32, l147)?;
            ops::i32_store8(vm, 0, l158, 2u32, l148)?;
            ops::i32_store(vm, 0, l158, 4u32, l152)?;
            ops::i32_store(vm, 0, l158, 8u32, l154)?;
            ops::i32_store(vm, 0, l158, 12u32, l156)?;
            ops::i64_store(vm, 0, l158, 16u32, l157)?;
            l159 = l158;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l159);
        } else {
        }
    }
    l160 = 0i32;
    vm.deduct_1(host)?;
    l161 = 0i32;
    l162 = 2i32;
    l163 = 0i64;
    l164 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l165 = s_i32_0;
    ops::i64_store(vm, 0, l165, 0u32, l163)?;
    ops::i64_store(vm, 0, l165, 8u32, l164)?;
    l166 = l165;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l167 = s_i32_0;
    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
    l168 = l167;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l169 = s_i32_0;
    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
    l170 = l169;
    l171 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l172 = s_i32_0;
    ops::i32_store8(vm, 0, l172, 0u32, l160)?;
    ops::i32_store8(vm, 0, l172, 1u32, l161)?;
    ops::i32_store8(vm, 0, l172, 2u32, l162)?;
    ops::i32_store(vm, 0, l172, 4u32, l166)?;
    ops::i32_store(vm, 0, l172, 8u32, l168)?;
    ops::i32_store(vm, 0, l172, 12u32, l170)?;
    ops::i64_store(vm, 0, l172, 16u32, l171)?;
    l173 = l172;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l173);
    }

    #[inline(never)]
    pub fn f_583926fee6eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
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
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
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
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l8, 270i32) != 0 {
                    l9 = 1114382i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    l12 = 1114383i64;
                    l13 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_3;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l11, l14, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l15 = 1114372i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114373i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l17, l20, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_12;
                            }
                            l21 = 1114112i64;
                            l22 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_2;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l24 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_14: {
                                if ops::i32_eq(l24, 204i32) != 0 {
                                    break 'blk_12;
                                } else {
                                }
                            }
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l8, 2203i32) != 0 {
                    l25 = ops::i64_add(l4, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l27 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                            l25 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l25, host)?;
                    l28 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l28, l2) != 0 {
                            s_i64_0 = l28;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l29 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l25, l29, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l30 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l30);
                        } else {
                        }
                    }
                    l25 = l28;
                    'blk_19: {
                        if ops::i64_lt_u(l25, l2) != 0 {
                            l31 = 1114112i64;
                            l32 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l33 = s_i32_2;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l33, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l25, host)?;
                            l34 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l34, 8u32)?;
                            l25 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l25, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l25, host)?;
                            l25 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l25, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l35 = 1114112i64;
                                    l36 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l37 = s_i32_2;
                                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l37, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 2205i32);
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l25 = ops::i64_add(l25, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l25, host)?;
                            l38 = s_i64_0;
                            'blk_25: {
                                if ops::i64_lt_u(l38, l2) != 0 {
                                    s_i64_0 = l38;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l39 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l25, l39, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l40 = 1i32;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l40);
                                } else {
                                }
                            }
                            l25 = l38;
                            'blk_27: {
                                if ops::i64_lt_u(l25, l2) != 0 {
                                    l41 = 1114112i64;
                                    l42 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l43 = s_i32_2;
                                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l43, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l25, host)?;
                                    l44 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                                    l25 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l45 = 1116315i64;
                    l46 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_2;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = 1116316i64;
                    l49 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_3;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l47, l50, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_29: {
                if ops::i32_eq(l8, 2240i32) != 0 {
                    l51 = 1116352i64;
                    l52 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_2;
                    ops::i64_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    l54 = 1116353i64;
                    l55 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_3;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l53, l56, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_30: {
                if ops::i32_eq(l8, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 2200i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l57 = ops::i64_add(l4, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l57, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            l59 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l59, 8u32)?;
                            l57 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l57, host)?;
                    l60 = s_i64_0;
                    'blk_33: {
                        if ops::i64_lt_u(l60, l2) != 0 {
                            s_i64_0 = l60;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l61 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l57, l61, host)?;
                    'blk_34: {
                        if s_i32_0 != 0 {
                            l62 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l62);
                        } else {
                        }
                    }
                    l4 = l60;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_35: {
                if ops::i32_eq(l8, 2223i32) != 0 {
                    l63 = ops::i64_add(l4, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l63, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                            l65 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l65, 8u32)?;
                            l63 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l63, host)?;
                    l66 = s_i64_0;
                    'blk_37: {
                        if ops::i64_lt_u(l66, l2) != 0 {
                            s_i64_0 = l66;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l67 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l63, l67, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l68 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l68);
                        } else {
                        }
                    }
                    l4 = l66;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l8, 2217i32) != 0 {
                    l69 = 1116329i64;
                    l70 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_2;
                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    l72 = 1116330i64;
                    l73 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_3;
                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l71, l74, host)?;
                    l75 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_40: {
                        if ops::i64_lt_u(l75, l2) != 0 {
                            s_i64_2 = l75;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l76 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l76);
                        } else {
                        }
                    }
                    l4 = l75;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_42: {
                if ops::i32_eq(l8, 2224i32) != 0 {
                    l77 = 1116336i64;
                    l78 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l79 = s_i32_2;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    l80 = 1116337i64;
                    l81 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l82 = s_i32_3;
                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l79, l82, host)?;
                    l83 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_43: {
                        if ops::i64_lt_u(l83, l2) != 0 {
                            s_i64_2 = l83;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l84 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l84);
                        } else {
                        }
                    }
                    l4 = l83;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_45: {
                if ops::i32_eq(l8, 2230i32) != 0 {
                    l85 = 1116342i64;
                    l86 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_2;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    vm.deduct_1(host)?;
                    l88 = 1116343i64;
                    l89 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_3;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l87, l90, host)?;
                    l91 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_46: {
                        if ops::i64_lt_u(l91, l2) != 0 {
                            s_i64_2 = l91;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l92 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l92);
                        } else {
                        }
                    }
                    l4 = l91;
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l93 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l93);
    }

    #[inline(never)]
    pub fn f_73a8d0a8bc38(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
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
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    l6 = 0i32;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_1;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l12, 255i32) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l7, l2) != 0 {
                            l7 = l2;
                        } else {
                        }
                    }
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l12, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l12, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l12, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l12, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l7, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l12, 203i32) != 0 {
                    l7 = ops::i64_add(l7, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                                break 'blk_10;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l7 = ops::i64_add(l7, 1i64);
                            'blk_12: {
                                if ops::i32_eq(l16, 204i32) != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l12, 270i32) != 0 {
                    l17 = 1114382i64;
                    l18 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_2;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    l20 = 1114383i64;
                    l21 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_3;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l7, l19, l22, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l12, 260i32) != 0 {
                    l5 = 1i32;
                    l23 = 1114372i64;
                    l24 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_2;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = 1114373i64;
                    l27 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_3;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l7, l25, l28, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_15: {
                if ops::i32_ne(l12, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                        } else {
                        }
                    }
                    'blk_17: {
                        if ops::i32_eq(l12, 2199i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l12, 2200i32);
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l29 = ops::i64_add(l7, 1i64);
                            'blk_19: {
                                if ops::i64_lt_u(l29, l2) != 0 {
                                    l30 = 1114112i64;
                                    l31 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l32 = s_i32_2;
                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l29, l32, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l29, host)?;
                                    l33 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                            l34 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l34, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l12, 2203i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l12, 2217i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l12, 2224i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l12, 2230i32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l35 = ops::i64_add(l7, 2i64);
                                    'blk_26: {
                                        if ops::i64_lt_u(l35, l2) != 0 {
                                            l36 = 1114112i64;
                                            l37 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l38 = s_i32_2;
                                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l35, l38, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l35, host)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                                    l40 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l40, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    'blk_29: {
                                        if ops::i32_eq(l12, 2223i32) != 0 {
                                            l41 = ops::i64_add(l7, 3i64);
                                            'blk_30: {
                                                if ops::i64_lt_u(l41, l2) != 0 {
                                                    l42 = 1114112i64;
                                                    l43 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l44 = s_i32_2;
                                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l41, l44, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l41, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                                            l46 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, s_i32_1, host)?;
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
                        }
                    }
                    l6 = ops::i32_eq(l12, 6i32);
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
            l47 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_33: {
                if ops::i32_ne(l47, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l47, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            vm.deduct_1(host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                } else {
                }
            }
            l6 = 0i32;
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l48 = s_i32_0;
    l49 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l48)?;
    ops::i32_store8(vm, 0, l50, 4u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_6d901e44db7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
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
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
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
    let mut l67: i32 = 0i32;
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
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
            l6 = 1116315i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    l10 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l10 = s_i64_0;
        } else {
            l13 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l13);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l10, host)?;
    l10 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l10, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l16, host)?;
            l17 = 1114382i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l19, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l10, host)?;
    l21 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
    l10 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l10, host)?;
            l10 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l22 = 1114112i64;
                    l23 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_2;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l24, host)?;
                    l25 = 1116317i64;
                    l26 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_1;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l27, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l10, 1i64), host)?;
            l10 = s_i64_0;
            'blk_10: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l28 = 1114112i64;
                    l29 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_2;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l30, host)?;
                    l31 = 1114382i64;
                    l32 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_1;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l33, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l34 = l0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l10, host)?;
            l35 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
            l10 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l10, host)?;
    l10 = s_i64_0;
    'blk_12: {
        if ops::i64_ge_u(l10, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l36 = 1114112i64;
            l37 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_2;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l38, host)?;
            l39 = 1116318i64;
            l40 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_1;
            ops::i64_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l41, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l42 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    l43 = l10;
    l44 = l43;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            'blk_16: {
                if ops::i64_lt_u(l44, l2) != 0 {
                    l45 = 1114112i64;
                    l46 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_2;
                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l44, l47, host)?;
                    l48 = 1116318i64;
                    l49 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_1;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l50, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_14;
            }
            l51 = 1116318i64;
            l52 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_2;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = 1116319i64;
            l55 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_3;
            ops::i64_store(vm, 0, l56, 0u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l44, l53, l56, host)?;
            l44 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l44, host)?;
            l44 = s_i64_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l2, host)?;
    l57 = s_i32_0;
    l58 = l0;
    l59 = 0i64;
    l60 = l43;
    'blk_17: {
        if ops::i64_le_u(l59, l60) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
            s_i32_0 = ops::i64_le_u(l60, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            l61 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l58, l59, l60, host)?;
            l62 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l63 = s_i32_0;
            ops::i32_store8(vm, 0, l63, 0u32, l61)?;
            ops::i32_store(vm, 0, l63, 4u32, l62)?;
            s_i32_0 = l63;
        } else {
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l64)?;
            ops::i32_store(vm, 0, l67, 4u32, l66)?;
            s_i32_0 = l67;
        }
    }
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
            l69 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l57, l69, host)?;
        } else {
        }
    }
    l70 = l0;
    l71 = l44;
    l72 = l2;
    'blk_20: {
        if ops::i64_le_u(l71, l72) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l70, 4u32)?;
            s_i32_0 = ops::i64_le_u(l72, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l73 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l70, l71, l72, host)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
            ops::i32_store(vm, 0, l75, 4u32, l74)?;
            s_i32_0 = l75;
        } else {
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l77 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l76)?;
            ops::i32_store(vm, 0, l79, 4u32, l78)?;
            s_i32_0 = l79;
        }
    }
    l80 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
            l81 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l57, l81, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l57, host)?;
    l82 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_04d06a20fb22(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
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
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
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
    let mut l102: i32 = 0i32;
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
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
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
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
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
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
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
    let mut l254: i64 = 0i64;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i64 = 0i64;
    let mut l275: i64 = 0i64;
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
    let mut l296: i64 = 0i64;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i64 = 0i64;
    let mut l301: i32 = 0i32;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i64 = 0i64;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i64 = 0i64;
    let mut l312: i64 = 0i64;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i64 = 0i64;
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
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l6 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l6, l5) != 0 {
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            l10 = 1i32;
            l11 = 0i32;
            l12 = 0i32;
            l13 = 0i32;
            l14 = 0i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l8)?;
            ops::i32_store8(vm, 0, l34, 1u32, l9)?;
            ops::i32_store8(vm, 0, l34, 2u32, l10)?;
            ops::i32_store8(vm, 0, l34, 3u32, l11)?;
            ops::i32_store8(vm, 0, l34, 4u32, l12)?;
            ops::i32_store8(vm, 0, l34, 5u32, l13)?;
            ops::i32_store(vm, 0, l34, 8u32, l17)?;
            ops::i32_store(vm, 0, l34, 12u32, l19)?;
            ops::i32_store(vm, 0, l34, 16u32, l21)?;
            ops::i32_store(vm, 0, l34, 20u32, l23)?;
            ops::i32_store(vm, 0, l34, 24u32, l25)?;
            ops::i32_store(vm, 0, l34, 28u32, l27)?;
            ops::i32_store(vm, 0, l34, 32u32, l29)?;
            ops::i32_store(vm, 0, l34, 36u32, l31)?;
            ops::i32_store(vm, 0, l34, 40u32, l33)?;
            l35 = l34;
            l36 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l7)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    l39 = 1114112i64;
    l40 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_2;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l41, host)?;
    l42 = s_i32_0;
    l43 = 0i32;
    l45 = 1116305i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l44 = l47;
    l48 = 1116333i64;
    l49 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l50 = s_i32_1;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l50, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            l51 = 1116334i64;
            l52 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l44 = l53;
        } else {
            l54 = 1116304i64;
            l55 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_1;
            ops::i64_store(vm, 0, l56, 0u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, l56, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l57 = 0i32;
                    l58 = 0i32;
                    l59 = 0i32;
                    l60 = 1i32;
                    l61 = 0i32;
                    l62 = 0i32;
                    l63 = 0i32;
                    l64 = 0i64;
                    l65 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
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
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l84, 1u32, l59)?;
                    ops::i32_store8(vm, 0, l84, 2u32, l60)?;
                    ops::i32_store8(vm, 0, l84, 3u32, l61)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l62)?;
                    ops::i32_store8(vm, 0, l84, 5u32, l63)?;
                    ops::i32_store(vm, 0, l84, 8u32, l67)?;
                    ops::i32_store(vm, 0, l84, 12u32, l69)?;
                    ops::i32_store(vm, 0, l84, 16u32, l71)?;
                    ops::i32_store(vm, 0, l84, 20u32, l73)?;
                    ops::i32_store(vm, 0, l84, 24u32, l75)?;
                    ops::i32_store(vm, 0, l84, 28u32, l77)?;
                    ops::i32_store(vm, 0, l84, 32u32, l79)?;
                    ops::i32_store(vm, 0, l84, 36u32, l81)?;
                    ops::i32_store(vm, 0, l84, 40u32, l83)?;
                    l85 = l84;
                    l86 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l57)?;
                    ops::i32_store(vm, 0, l87, 4u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    l88 = l87;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l88);
                } else {
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l6, l42, l44, host)?;
    l89 = s_i64_0;
    l90 = l0;
    l91 = l6;
    l92 = l89;
    'blk_4: {
        if ops::i64_le_u(l91, l92) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l90, 4u32)?;
            s_i32_0 = ops::i64_le_u(l92, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l93 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l90, l91, l92, host)?;
            l94 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l95 = s_i32_0;
            ops::i32_store8(vm, 0, l95, 0u32, l93)?;
            ops::i32_store(vm, 0, l95, 4u32, l94)?;
            s_i32_0 = l95;
        } else {
            l96 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l99 = s_i32_0;
            ops::i32_store8(vm, 0, l99, 0u32, l96)?;
            ops::i32_store(vm, 0, l99, 4u32, l98)?;
            s_i32_0 = l99;
        }
    }
    l100 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
            l101 = s_i32_0;
            s_i32_0 = l101;
        } else {
            l102 = 0i32;
            l103 = 0i32;
            l104 = 0i32;
            l105 = 1i32;
            l106 = 0i32;
            l107 = 0i32;
            l108 = 0i32;
            l109 = 0i64;
            l110 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i64_store(vm, 0, l111, 0u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            l124 = l123;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            l126 = l125;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l129 = s_i32_0;
            ops::i32_store8(vm, 0, l129, 0u32, l103)?;
            ops::i32_store8(vm, 0, l129, 1u32, l104)?;
            ops::i32_store8(vm, 0, l129, 2u32, l105)?;
            ops::i32_store8(vm, 0, l129, 3u32, l106)?;
            ops::i32_store8(vm, 0, l129, 4u32, l107)?;
            ops::i32_store8(vm, 0, l129, 5u32, l108)?;
            ops::i32_store(vm, 0, l129, 8u32, l112)?;
            ops::i32_store(vm, 0, l129, 12u32, l114)?;
            ops::i32_store(vm, 0, l129, 16u32, l116)?;
            ops::i32_store(vm, 0, l129, 20u32, l118)?;
            ops::i32_store(vm, 0, l129, 24u32, l120)?;
            ops::i32_store(vm, 0, l129, 28u32, l122)?;
            ops::i32_store(vm, 0, l129, 32u32, l124)?;
            ops::i32_store(vm, 0, l129, 36u32, l126)?;
            ops::i32_store(vm, 0, l129, 40u32, l128)?;
            l130 = l129;
            l131 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store8(vm, 0, l132, 0u32, l102)?;
            ops::i32_store(vm, 0, l132, 4u32, l130)?;
            ops::i64_store(vm, 0, l132, 8u32, l131)?;
            l133 = l132;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l133);
        }
    }
    l134 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l6, 1i64), host)?;
    l135 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
    l136 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
    l138 = l139;
    'blk_7: {
        if ops::i64_lt_u(l135, l89) != 0 {
            l140 = 1114112i64;
            l141 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l142 = s_i32_2;
            ops::i64_store(vm, 0, l142, 0u32, l140)?;
            ops::i64_store(vm, 0, l142, 8u32, l141)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l142, host)?;
            l143 = 1114428i64;
            l144 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l145 = s_i32_1;
            ops::i64_store(vm, 0, l145, 0u32, l143)?;
            ops::i64_store(vm, 0, l145, 8u32, l144)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l145, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l135 = ops::i64_add(l135, 1i64);
                } else {
                    l146 = 1114112i64;
                    l147 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l148 = s_i32_2;
                    ops::i64_store(vm, 0, l148, 0u32, l146)?;
                    ops::i64_store(vm, 0, l148, 8u32, l147)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l148, host)?;
                    l149 = 1116306i64;
                    l150 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l151 = s_i32_1;
                    ops::i64_store(vm, 0, l151, 0u32, l149)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l151, 8u32, l150)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l151, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l135, 1i64), host)?;
                            l152 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l153 = 0i32;
                                    l154 = 0i32;
                                    l155 = 0i32;
                                    l156 = 1i32;
                                    l157 = 0i32;
                                    l158 = 0i32;
                                    l159 = 0i32;
                                    l160 = 0i64;
                                    l161 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l162 = s_i32_0;
                                    ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                    ops::i64_store(vm, 0, l162, 8u32, l161)?;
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
                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l176 = s_i32_0;
                                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                                    l177 = l176;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l178 = s_i32_0;
                                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                    l179 = l178;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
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
                                    l182 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l183 = s_i32_0;
                                    ops::i32_store8(vm, 0, l183, 0u32, l153)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l183, 4u32, l181)?;
                                    ops::i64_store(vm, 0, l183, 8u32, l182)?;
                                    l184 = l183;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l184);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                            l138 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l138, host)?;
                            l136 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l152, 8u32)?;
                            l135 = s_i64_0;
                        } else {
                            l185 = 0i32;
                            l186 = 0i32;
                            l187 = 0i32;
                            l188 = 1i32;
                            l189 = 0i32;
                            l190 = 0i32;
                            l191 = 0i32;
                            l192 = 0i64;
                            l193 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l194 = s_i32_0;
                            ops::i64_store(vm, 0, l194, 0u32, l192)?;
                            ops::i64_store(vm, 0, l194, 8u32, l193)?;
                            l195 = l194;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l196 = s_i32_0;
                            ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                            ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                            l197 = l196;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l198 = s_i32_0;
                            ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                            ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                            l199 = l198;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l200 = s_i32_0;
                            ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
                            ops::i32_store(vm, 0, l200, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l200, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
                            l201 = l200;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l202 = s_i32_0;
                            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                            l203 = l202;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l204 = s_i32_0;
                            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                            l205 = l204;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l206 = s_i32_0;
                            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                            ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                            l207 = l206;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l208 = s_i32_0;
                            ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
                            ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
                            l209 = l208;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l210 = s_i32_0;
                            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                            l211 = l210;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l212 = s_i32_0;
                            ops::i32_store8(vm, 0, l212, 0u32, l186)?;
                            ops::i32_store8(vm, 0, l212, 1u32, l187)?;
                            ops::i32_store8(vm, 0, l212, 2u32, l188)?;
                            ops::i32_store8(vm, 0, l212, 3u32, l189)?;
                            ops::i32_store8(vm, 0, l212, 4u32, l190)?;
                            ops::i32_store8(vm, 0, l212, 5u32, l191)?;
                            ops::i32_store(vm, 0, l212, 8u32, l195)?;
                            ops::i32_store(vm, 0, l212, 12u32, l197)?;
                            ops::i32_store(vm, 0, l212, 16u32, l199)?;
                            ops::i32_store(vm, 0, l212, 20u32, l201)?;
                            ops::i32_store(vm, 0, l212, 24u32, l203)?;
                            ops::i32_store(vm, 0, l212, 28u32, l205)?;
                            ops::i32_store(vm, 0, l212, 32u32, l207)?;
                            ops::i32_store(vm, 0, l212, 36u32, l209)?;
                            ops::i32_store(vm, 0, l212, 40u32, l211)?;
                            l213 = l212;
                            l214 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l215 = s_i32_0;
                            ops::i32_store8(vm, 0, l215, 0u32, l185)?;
                            ops::i32_store(vm, 0, l215, 4u32, l213)?;
                            ops::i64_store(vm, 0, l215, 8u32, l214)?;
                            l216 = l215;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l216);
                        }
                    }
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l217 = s_i32_0;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l135, l89)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l135, host)?;
            l135 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l135, l89) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l218 = 1114112i64;
                    l219 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l220 = s_i32_2;
                    ops::i64_store(vm, 0, l220, 0u32, l218)?;
                    ops::i64_store(vm, 0, l220, 8u32, l219)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l220, host)?;
                    l221 = 1116307i64;
                    l222 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l223 = s_i32_1;
                    ops::i64_store(vm, 0, l223, 0u32, l221)?;
                    ops::i64_store(vm, 0, l223, 8u32, l222)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l223, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l135, 1i64), host)?;
            l224 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l224, 0u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l225 = 0i32;
                    l226 = 0i32;
                    l227 = 0i32;
                    l228 = 1i32;
                    l229 = 0i32;
                    l230 = 0i32;
                    l231 = 0i32;
                    l232 = 0i64;
                    l233 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l234 = s_i32_0;
                    ops::i64_store(vm, 0, l234, 0u32, l232)?;
                    ops::i64_store(vm, 0, l234, 8u32, l233)?;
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
                    ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                    ops::i32_store(vm, 0, l242, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l242, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                    l243 = l242;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
                    ops::i32_store(vm, 0, l244, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l244, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
                    l245 = l244;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l246 = s_i32_0;
                    ops::i32_store(vm, 0, l246, 0u32, ops::i32_add(l246, 16i32))?;
                    ops::i32_store(vm, 0, l246, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l246, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l246, 12u32, 1i32)?;
                    l247 = l246;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l248 = s_i32_0;
                    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
                    ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
                    l249 = l248;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l250 = s_i32_0;
                    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                    l251 = l250;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l252 = s_i32_0;
                    ops::i32_store8(vm, 0, l252, 0u32, l226)?;
                    ops::i32_store8(vm, 0, l252, 1u32, l227)?;
                    ops::i32_store8(vm, 0, l252, 2u32, l228)?;
                    ops::i32_store8(vm, 0, l252, 3u32, l229)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l252, 4u32, l230)?;
                    ops::i32_store8(vm, 0, l252, 5u32, l231)?;
                    ops::i32_store(vm, 0, l252, 8u32, l235)?;
                    ops::i32_store(vm, 0, l252, 12u32, l237)?;
                    ops::i32_store(vm, 0, l252, 16u32, l239)?;
                    ops::i32_store(vm, 0, l252, 20u32, l241)?;
                    ops::i32_store(vm, 0, l252, 24u32, l243)?;
                    ops::i32_store(vm, 0, l252, 28u32, l245)?;
                    ops::i32_store(vm, 0, l252, 32u32, l247)?;
                    ops::i32_store(vm, 0, l252, 36u32, l249)?;
                    ops::i32_store(vm, 0, l252, 40u32, l251)?;
                    l253 = l252;
                    l254 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l255 = s_i32_0;
                    ops::i32_store8(vm, 0, l255, 0u32, l225)?;
                    ops::i32_store(vm, 0, l255, 4u32, l253)?;
                    ops::i64_store(vm, 0, l255, 8u32, l254)?;
                    l256 = l255;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l256);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l224, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l217, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l224, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l135 = s_i64_0;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l135, l89)) != 0 {
                        break 'blk_16;
                    }
                    l257 = 1114112i64;
                    l258 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l259 = s_i32_2;
                    ops::i64_store(vm, 0, l259, 0u32, l257)?;
                    ops::i64_store(vm, 0, l259, 8u32, l258)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l259, host)?;
                    l260 = s_i32_0;
                    l261 = 1116308i64;
                    l262 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l263 = s_i32_1;
                    ops::i64_store(vm, 0, l263, 0u32, l261)?;
                    ops::i64_store(vm, 0, l263, 8u32, l262)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l260, l263, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l135 = ops::i64_add(l135, 1i64);
                            break 'blk_16;
                        } else {
                        }
                    }
                    l264 = 1116309i64;
                    l265 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l266 = s_i32_1;
                    ops::i64_store(vm, 0, l266, 0u32, l264)?;
                    ops::i64_store(vm, 0, l266, 8u32, l265)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l260, l266, host)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l267 = 0i32;
                            l268 = 0i32;
                            l269 = 0i32;
                            l270 = 1i32;
                            l271 = 0i32;
                            l272 = 0i32;
                            l273 = 0i32;
                            l274 = 0i64;
                            l275 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l276 = s_i32_0;
                            ops::i64_store(vm, 0, l276, 0u32, l274)?;
                            ops::i64_store(vm, 0, l276, 8u32, l275)?;
                            l277 = l276;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l278 = s_i32_0;
                            ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
                            ops::i32_store(vm, 0, l278, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l278, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
                            l279 = l278;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l280 = s_i32_0;
                            ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
                            ops::i32_store(vm, 0, l280, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l280, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
                            l281 = l280;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l282 = s_i32_0;
                            ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                            ops::i32_store(vm, 0, l282, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                            l283 = l282;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l284 = s_i32_0;
                            ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
                            ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
                            l285 = l284;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l286 = s_i32_0;
                            ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                            ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                            l287 = l286;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l288 = s_i32_0;
                            ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
                            ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
                            l289 = l288;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l290 = s_i32_0;
                            ops::i32_store(vm, 0, l290, 0u32, ops::i32_add(l290, 16i32))?;
                            ops::i32_store(vm, 0, l290, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l290, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l290, 12u32, 1i32)?;
                            l291 = l290;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l292 = s_i32_0;
                            ops::i32_store(vm, 0, l292, 0u32, ops::i32_add(l292, 16i32))?;
                            ops::i32_store(vm, 0, l292, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l292, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l292, 12u32, 1i32)?;
                            l293 = l292;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l294 = s_i32_0;
                            ops::i32_store8(vm, 0, l294, 0u32, l268)?;
                            ops::i32_store8(vm, 0, l294, 1u32, l269)?;
                            ops::i32_store8(vm, 0, l294, 2u32, l270)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l294, 3u32, l271)?;
                            ops::i32_store8(vm, 0, l294, 4u32, l272)?;
                            ops::i32_store8(vm, 0, l294, 5u32, l273)?;
                            ops::i32_store(vm, 0, l294, 8u32, l277)?;
                            ops::i32_store(vm, 0, l294, 12u32, l279)?;
                            ops::i32_store(vm, 0, l294, 16u32, l281)?;
                            ops::i32_store(vm, 0, l294, 20u32, l283)?;
                            ops::i32_store(vm, 0, l294, 24u32, l285)?;
                            ops::i32_store(vm, 0, l294, 28u32, l287)?;
                            ops::i32_store(vm, 0, l294, 32u32, l289)?;
                            ops::i32_store(vm, 0, l294, 36u32, l291)?;
                            ops::i32_store(vm, 0, l294, 40u32, l293)?;
                            l295 = l294;
                            l296 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l297 = s_i32_0;
                            ops::i32_store8(vm, 0, l297, 0u32, l267)?;
                            ops::i32_store(vm, 0, l297, 4u32, l295)?;
                            ops::i64_store(vm, 0, l297, 8u32, l296)?;
                            l298 = l297;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l298);
                        } else {
                        }
                    }
                    l135 = ops::i64_add(l135, 1i64);
                    'blk_20: {
                        if ops::i64_ge_u(l135, l89) != 0 {
                            break 'blk_16;
                        } else {
                        }
                    }
                    l299 = 1114112i64;
                    l300 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l301 = s_i32_2;
                    ops::i64_store(vm, 0, l301, 0u32, l299)?;
                    ops::i64_store(vm, 0, l301, 8u32, l300)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l301, host)?;
                    l302 = 1114382i64;
                    l303 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l304 = s_i32_1;
                    ops::i64_store(vm, 0, l304, 0u32, l302)?;
                    ops::i64_store(vm, 0, l304, 8u32, l303)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l304, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l135, host)?;
                            l305 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l305, 8u32)?;
                            l135 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l135, host)?;
                            l306 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l306, 0u32)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l306, 4u32)?;
                                    l307 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l307, 8u32)?;
                                    l135 = s_i64_0;
                                } else {
                                    break 'blk_16;
                                }
                            }
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l135, l89) != 0 {
                            l308 = 1114112i64;
                            l309 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l310 = s_i32_2;
                            ops::i64_store(vm, 0, l310, 0u32, l308)?;
                            ops::i64_store(vm, 0, l310, 8u32, l309)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l135, l310, host)?;
                            l311 = 1114428i64;
                            l312 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l313 = s_i32_1;
                            ops::i64_store(vm, 0, l313, 0u32, l311)?;
                            ops::i64_store(vm, 0, l313, 8u32, l312)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l313, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l135 = ops::i64_add(l135, 1i64);
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l135, host)?;
                                    l314 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l314, 8u32)?;
                                    l135 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l315 = ops::i64_sub(l89, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l135, l315, host)?;
    l316 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l316, 0u32)?;
    l317 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l0, ops::i64_add(l6, 1i64), l315, host)?;
    l318 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l0, l135, l315, host)?;
    l319 = s_i32_0;
    l320 = 1i32;
    l321 = l43;
    l322 = l2;
    l323 = 1i32;
    l324 = l319;
    l325 = 0i32;
    l326 = 1i32;
    l327 = 0i64;
    l328 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l329 = s_i32_0;
    ops::i64_store(vm, 0, l329, 0u32, l327)?;
    ops::i64_store(vm, 0, l329, 8u32, l328)?;
    l330 = l329;
    l331 = l136;
    l332 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l217, host)?;
    l333 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l334 = s_i32_0;
    ops::i32_store(vm, 0, l334, 0u32, ops::i32_add(l334, 16i32))?;
    ops::i32_store(vm, 0, l334, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l334, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l334, 12u32, 1i32)?;
    l335 = l334;
    l336 = l317;
    l337 = l318;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l338 = s_i32_0;
    ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
    ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
    l339 = l338;
    l340 = l134;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l341 = s_i32_0;
    ops::i32_store8(vm, 0, l341, 0u32, l321)?;
    ops::i32_store8(vm, 0, l341, 1u32, l322)?;
    ops::i32_store8(vm, 0, l341, 2u32, l323)?;
    ops::i32_store8(vm, 0, l341, 3u32, l324)?;
    ops::i32_store8(vm, 0, l341, 4u32, l325)?;
    ops::i32_store8(vm, 0, l341, 5u32, l326)?;
    ops::i32_store(vm, 0, l341, 8u32, l330)?;
    ops::i32_store(vm, 0, l341, 12u32, l331)?;
    ops::i32_store(vm, 0, l341, 16u32, l332)?;
    ops::i32_store(vm, 0, l341, 20u32, l333)?;
    ops::i32_store(vm, 0, l341, 24u32, l335)?;
    ops::i32_store(vm, 0, l341, 28u32, l336)?;
    ops::i32_store(vm, 0, l341, 32u32, l337)?;
    ops::i32_store(vm, 0, l341, 36u32, l339)?;
    ops::i32_store(vm, 0, l341, 40u32, l340)?;
    l342 = l341;
    l343 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l344 = s_i32_0;
    ops::i32_store8(vm, 0, l344, 0u32, l320)?;
    ops::i32_store(vm, 0, l344, 4u32, l342)?;
    ops::i64_store(vm, 0, l344, 8u32, l343)?;
    l345 = l344;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l345);
    }

    #[inline(never)]
    pub fn f_8e09cf2905c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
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
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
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
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l7, 0i64) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, 0i64, l15, host)?;
    l16 = s_i32_0;
    l17 = 1116304i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = 1116333i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l22, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l6, 0i64, 0i32, 0i32, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l29 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l30 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
            l35 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l35, l7) != 0 {
                    l36 = 1114112i64;
                    l37 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_2;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l38, host)?;
                    l39 = 1114428i64;
                    l40 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_1;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l41, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l35 = ops::i64_add(l35, 1i64);
                        } else {
                            l42 = 1114112i64;
                            l43 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_2;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l44, host)?;
                            l45 = 1116306i64;
                            l46 = 0i64;
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l47, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l6, ops::i64_add(l35, 1i64), host)?;
                                    l48 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l48, 8u32)?;
                                    l35 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l49 = l35;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, l7)) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, l35, host)?;
                    l35 = s_i64_0;
                    'blk_12: {
                        if ops::i64_ge_u(l35, l7) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l50 = 1114112i64;
                            l51 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l52 = s_i32_2;
                            ops::i64_store(vm, 0, l52, 0u32, l50)?;
                            ops::i64_store(vm, 0, l52, 8u32, l51)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l52, host)?;
                            l53 = 1116307i64;
                            l54 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l55 = s_i32_1;
                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l55, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    l56 = 1116307i64;
                    l57 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_2;
                    ops::i64_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    l59 = 1116308i64;
                    l60 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_3;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l6, l35, l58, l61, host)?;
                    l35 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            l62 = l6;
            l63 = l49;
            l64 = l35;
            'blk_14: {
                if ops::i64_le_u(l63, l64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i64_le_u(l64, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l65 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l62, l63, l64, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                    s_i32_0 = l67;
                } else {
                    l68 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l68)?;
                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = l73;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    s_i32_0 = l74;
                }
            }
            l75 = s_i32_0;
            l76 = l6;
            l77 = l35;
            l78 = ops::i64_sub(l7, 1i64);
            'blk_17: {
                if ops::i64_le_u(l77, l78) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l76, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l78, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l79 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l76, l77, l78, host)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                    ops::i32_store(vm, 0, l81, 4u32, l80)?;
                    s_i32_0 = l81;
                } else {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l82)?;
                    ops::i32_store(vm, 0, l85, 4u32, l84)?;
                    s_i32_0 = l85;
                }
            }
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l87, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    s_i32_0 = l88;
                }
            }
            l89 = s_i32_0;
            l90 = l0;
            l91 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            l92 = s_i32_0;
            l93 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 3u32)?;
            l94 = s_i32_0;
            l95 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l29, 20u32)?;
            l96 = s_i32_0;
            l97 = l75;
            s_i32_0 = ops::i32_load(vm, 0, l29, 28u32)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 32u32)?;
            l99 = s_i32_0;
            l100 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l90)?;
            ops::i32_store(vm, 0, l101, 4u32, l91)?;
            ops::i32_store8(vm, 0, l101, 8u32, l92)?;
            ops::i32_store8(vm, 0, l101, 9u32, l93)?;
            ops::i32_store8(vm, 0, l101, 10u32, l94)?;
            ops::i32_store8(vm, 0, l101, 11u32, l95)?;
            ops::i32_store(vm, 0, l101, 12u32, l96)?;
            ops::i32_store(vm, 0, l101, 16u32, l97)?;
            ops::i32_store(vm, 0, l101, 20u32, l98)?;
            ops::i32_store(vm, 0, l101, 24u32, l99)?;
            ops::i32_store(vm, 0, l101, 28u32, l100)?;
            l102 = l101;
            l103 = 1i32;
            l104 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 16u32, l104)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l107 = s_i32_0;
            ops::i32_store8(vm, 0, l107, 0u32, l103)?;
            ops::i32_store(vm, 0, l107, 4u32, l106)?;
            l108 = l107;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l108);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l6, 0i64, host)?;
    l109 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 0u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l113 = s_i32_0;
            ops::i32_store8(vm, 0, l113, 0u32, l110)?;
            ops::i32_store(vm, 0, l113, 4u32, l112)?;
            l114 = l113;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l114);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l6, 0i64, l7, host)?;
    l115 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
    l116 = s_i32_0;
    'blk_21: {
        if l4 != 0 {
            s_i32_0 = ops::i32_ne(l116, l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l117 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l120 = s_i32_0;
            ops::i32_store8(vm, 0, l120, 0u32, l117)?;
            ops::i32_store(vm, 0, l120, 4u32, l119)?;
            l121 = l120;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l121);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
    l122 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l122, l1, host)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l122, l1, host)?;
            l122 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l6, host)?;
    l123 = s_i32_0;
    l124 = l0;
    l125 = l1;
    l126 = l116;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 1u32)?;
    l127 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l123, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l123, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l128 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 2u32)?;
    l129 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    l133 = l132;
    l134 = l122;
    s_i32_2 = ops::i32_load(vm, 0, l123, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l123, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l135 = s_i32_0;
    l136 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, l124)?;
    ops::i32_store(vm, 0, l137, 4u32, l125)?;
    ops::i32_store8(vm, 0, l137, 8u32, l126)?;
    ops::i32_store8(vm, 0, l137, 9u32, l127)?;
    ops::i32_store8(vm, 0, l137, 10u32, l128)?;
    ops::i32_store8(vm, 0, l137, 11u32, l129)?;
    ops::i32_store(vm, 0, l137, 12u32, l131)?;
    ops::i32_store(vm, 0, l137, 16u32, l133)?;
    ops::i32_store(vm, 0, l137, 20u32, l134)?;
    ops::i32_store(vm, 0, l137, 24u32, l135)?;
    ops::i32_store(vm, 0, l137, 28u32, l136)?;
    l138 = l137;
    l139 = 1i32;
    l140 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 16u32, l140)?;
    l142 = l141;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l143 = s_i32_0;
    ops::i32_store8(vm, 0, l143, 0u32, l139)?;
    ops::i32_store(vm, 0, l143, 4u32, l142)?;
    l144 = l143;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l144);
    }

    #[inline(never)]
    pub fn f_465786355d6e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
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
    l6 = s_i32_0;
    l7 = 1116311i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l10 = s_i32_0;
            l11 = 1116312i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, l13, host)?;
            l14 = l0;
            l15 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l16 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_le_u(l15, l16) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l16, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l14, l15, l16, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                } else {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                }
            }
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l25 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l25, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
            l26 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_2;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l29, host)?;
            l30 = 1114630i64;
            l31 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_1;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l33 = 1116315i64;
                    l34 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l35 = s_i32_1;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l35, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l36 = 1116329i64;
                            l37 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l38 = s_i32_1;
                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l38, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l39 = 1116335i64;
                                    l40 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l41 = s_i32_1;
                                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l41, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l42 = 1116336i64;
                                            l43 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l44 = s_i32_1;
                                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l44, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l45 = 1116342i64;
                                                    l46 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l47 = s_i32_1;
                                                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l47, host)?;
                                                }
                                            }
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
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l48 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l48, l6, host)?;
            vm.deduct_1(host)?;
            l49 = 1114629i64;
            l50 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_1;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l48, l51, host)?;
            l52 = l0;
            l53 = 2i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l54 = ops::i64_extend_i32_u(s_i32_0);
            'blk_13: {
                if ops::i64_le_u(l53, l54) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l54, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l55 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l52, l53, l54, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                    s_i32_0 = l57;
                } else {
                    l58 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                    s_i32_0 = l61;
                }
            }
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                    l63 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l48, l63, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l48, host)?;
            l64 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l64);
        } else {
        }
    }
    l65 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_4b66c553bc90(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_add(ops::i64_extend_i32_u(s_i32_1), 32i64)), host)?;
    l6 = s_i32_0;
    s_i32_0 = l6;
    'blk_1: {
        if l0 != 0 {
            l7 = 1116333i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_1 = l9;
        } else {
            l10 = 1116304i64;
            l11 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_1 = l12;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            l13 = 1116306i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, l15, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l2, l16, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
        } else {
            l17 = 1114428i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, l19, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, l4, host)?;
    s_i32_0 = l6;
    'blk_3: {
        if l0 != 0 {
            l20 = 1116334i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_1 = l22;
        } else {
            l23 = 1116305i64;
            l24 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_1;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_1 = l25;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    l26 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_1227703a1efd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l6 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    l7 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l7, host)?;
            l7 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l7, l5) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l8 = 1114112i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l7, l10, host)?;
                    l11 = 1116307i64;
                    l12 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_1;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l13, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l14 = 1116307i64;
            l15 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = 1116308i64;
            l18 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_3;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l7, l16, l19, host)?;
            l20 = s_i64_0;
            l21 = l0;
            l22 = l7;
            l23 = l20;
            'blk_5: {
                if ops::i64_le_u(l22, l23) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l23, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l24 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l21, l22, l23, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                    s_i32_0 = l26;
                } else {
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                    s_i32_0 = l30;
                }
            }
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                    l32 = s_i32_0;
                    l33 = 0i32;
                    'blk_8: {
                        if l6 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l32, 1i64, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l33 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_11: {
                        if ops::i32_eqz(l33) != 0 {
                            l35 = 0i32;
                            l36 = 0i64;
                            'blk_12: {
                                'blk_13: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_12;
                                    }
                                    l37 = l36;
                                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                    'blk_14: {
                                        if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l38 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l3, l37, host)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                                            ops::i32_store(vm, 0, l40, 4u32, l39)?;
                                            s_i32_0 = l40;
                                        } else {
                                            l41 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l42 = s_i32_0;
                                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                            l43 = l42;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l44 = s_i32_0;
                                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                            s_i32_0 = l44;
                                        }
                                    }
                                    l45 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                            l46 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l46, l32, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l47 = s_i32_0;
                                    'blk_16: {
                                        if l47 != 0 {
                                            l35 = 1i32;
                                            break 'blk_12;
                                        } else {
                                        }
                                    }
                                    l36 = ops::i64_add(l36, 1i64);
                                    continue 'blk_13;
                                    break 'blk_13;
                                }
                            }
                            'blk_17: {
                                if ops::i32_eqz(l35) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l3, l32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l4, l32, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l7 = l20;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l48 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    l49 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_8fc481c972a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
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
    let mut l138: i64 = 0i64;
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
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l4;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l14 = l4;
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
            ops::i32_store(vm, 0, l20, 0u32, l14)?;
            ops::i32_store8(vm, 0, l20, 4u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l25, 64i64, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l27, 64i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_5: {
                l33 = 1114758i64;
                l34 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l35 = s_i32_2;
                ops::i64_store(vm, 0, l35, 0u32, l33)?;
                ops::i64_store(vm, 0, l35, 8u32, l34)?;
                l36 = 1114112i64;
                l37 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l38 = s_i32_4;
                ops::i64_store(vm, 0, l38, 0u32, l36)?;
                ops::i64_store(vm, 0, l38, 8u32, l37)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l32, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l4, 1i32, l35, 0i32, l38, 1i32, s_i32_6, host)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l40 = l4;
                        l41 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l42 = s_i32_0;
                        ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                        ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                        l43 = l42;
                        s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                        l44 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l45 = s_i32_0;
                        ops::i32_store(vm, 0, l45, 0u32, l40)?;
                        ops::i32_store8(vm, 0, l45, 4u32, l41)?;
                        ops::i32_store(vm, 0, l45, 8u32, l43)?;
                        ops::i32_store(vm, 0, l45, 12u32, l44)?;
                        l46 = l45;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l46);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                l47 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                l48 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                l49 = s_i32_0;
                l50 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l50, l49) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 4i32)), 0u32)?;
                        l51 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l52, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l4, l52, host)?;
                            l53 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l54 = l4;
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
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l60);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                            'blk_13: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l62 = 1114112i64;
                                    l63 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l64 = s_i32_2;
                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l61, 0i64, l64, host)?;
                                    l65 = 1114696i64;
                                    l66 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l67 = s_i32_1;
                                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l67, host)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l68 = 1114112i64;
                                            l69 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l70 = s_i32_2;
                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l61, 2i64, l70, host)?;
                                            l71 = 1114686i64;
                                            l72 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l73 = s_i32_1;
                                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l73, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l74 = 1114112i64;
                            l75 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l76 = s_i32_2;
                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l61, 1i64, l76, host)?;
                            l77 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l77, host)?;
                            l78 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l4, l77, l2, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l80 = l4;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                                    l84 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l85, 4u32, l81)?;
                                    ops::i32_store(vm, 0, l85, 8u32, l83)?;
                                    ops::i32_store(vm, 0, l85, 12u32, l84)?;
                                    l86 = l85;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l86);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l87, host)?;
                            vm.deduct_1(host)?;
                            l88 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                            'blk_18: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l89 = 1114112i64;
                                    l90 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l91 = s_i32_2;
                                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l88, 0i64, l91, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l4, l52, host)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 0u32)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 4u32)?;
                                    'blk_20: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l93 = l4;
                                            l94 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l95 = s_i32_0;
                                            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                            l96 = l95;
                                            s_i32_0 = ops::i32_load(vm, 0, l92, 12u32)?;
                                            l97 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l98 = s_i32_0;
                                            ops::i32_store(vm, 0, l98, 0u32, l93)?;
                                            ops::i32_store8(vm, 0, l98, 4u32, l94)?;
                                            ops::i32_store(vm, 0, l98, 8u32, l96)?;
                                            ops::i32_store(vm, 0, l98, 12u32, l97)?;
                                            l99 = l98;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l99);
                                        } else {
                                        }
                                    }
                                    s_i32_2 = ops::i32_load(vm, 0, l92, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l77, 1i32, s_i32_2, l87, host)?;
                                    l87 = s_i32_0;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l77, l78, l87, 0i32, 1i32, host)?;
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                                    l102 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                                    l103 = s_i32_0;
                                    l104 = 0i32;
                                    'blk_22: {
                                        'blk_23: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l104, l103) != 0 {
                                                break 'blk_22;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l102, ops::i32_mul(l104, 4i32)), 0u32)?;
                                            l105 = s_i32_0;
                                            'blk_24: {
                                                s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
                                                l106 = s_i32_0;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l106, host)?;
                                                l107 = s_i64_0;
                                                l108 = l107;
                                                s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                'blk_25: {
                                                    if ops::i64_lt_u(l108, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l109 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l24, l108, host)?;
                                                        l110 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l111 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l111, 0u32, l109)?;
                                                        ops::i32_store(vm, 0, l111, 4u32, l110)?;
                                                        s_i32_0 = l111;
                                                    } else {
                                                        l112 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l113 = s_i32_0;
                                                        ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                                        ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                                        l114 = l113;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l115 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l115, 0u32, l112)?;
                                                        ops::i32_store(vm, 0, l115, 4u32, l114)?;
                                                        s_i32_0 = l115;
                                                    }
                                                }
                                                l116 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
                                                'blk_26: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                                                        l117 = s_i32_0;
                                                        s_i32_0 = l117;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l118 = s_i32_0;
                                                        ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                                        ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                                        s_i32_0 = l118;
                                                    }
                                                }
                                                l119 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l119, l106, host)?;
                                                'blk_27: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l119, 4u32)?;
                                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                        l120 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l120, l119, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l120, l106, host)?;
                                                        l121 = l107;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l120, host)?;
                                                        l122 = s_i32_0;
                                                        s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                        'blk_28: {
                                                            if ops::i64_lt_u(l121, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l24, l121, l122, host)?;
                                                                l123 = 1i32;
                                                                l124 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l125 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                                                                ops::i32_store8(vm, 0, l125, 1u32, l124)?;
                                                                s_i32_0 = l125;
                                                            } else {
                                                                l126 = 0i32;
                                                                l127 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l128 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l128, 0u32, l126)?;
                                                                ops::i32_store8(vm, 0, l128, 1u32, l127)?;
                                                                s_i32_0 = l128;
                                                            }
                                                        }
                                                        l129 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 0u32)?;
                                                        'blk_29: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l129, 1u32)?;
                                                                l130 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l22, l105, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l104 = ops::i32_add(l104, 1i32);
                                            continue 'blk_23;
                                            break 'blk_23;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_30: {
                                if l2 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l77, l78, l87, 1i32, 1i32, host)?;
                                    l131 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l131, 0u32)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l131, 4u32)?;
                                            l132 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                                            l133 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                                            l134 = s_i32_0;
                                            l135 = 0i32;
                                            'blk_32: {
                                                'blk_33: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l135, l134) != 0 {
                                                        break 'blk_32;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l133, ops::i32_mul(l135, 4i32)), 0u32)?;
                                                    l136 = s_i32_0;
                                                    'blk_34: {
                                                        s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
                                                        l137 = s_i32_0;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l137, host)?;
                                                        l138 = s_i64_0;
                                                        l139 = l138;
                                                        s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                        'blk_35: {
                                                            if ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l140 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l26, l139, host)?;
                                                                l141 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l142 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                                                                ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                                                s_i32_0 = l142;
                                                            } else {
                                                                l143 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l144 = s_i32_0;
                                                                ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                                                                ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                                                                l145 = l144;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l146 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l146, 0u32, l143)?;
                                                                ops::i32_store(vm, 0, l146, 4u32, l145)?;
                                                                s_i32_0 = l146;
                                                            }
                                                        }
                                                        l147 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
                                                        'blk_36: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
                                                                l148 = s_i32_0;
                                                                s_i32_0 = l148;
                                                            } else {
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l149 = s_i32_0;
                                                                ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                                                                ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                                                                s_i32_0 = l149;
                                                            }
                                                        }
                                                        l150 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l150, l137, host)?;
                                                        'blk_37: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l150, 4u32)?;
                                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                                l151 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l151, l150, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l151, l137, host)?;
                                                                l152 = l138;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l151, host)?;
                                                                l153 = s_i32_0;
                                                                s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                                'blk_38: {
                                                                    if ops::i64_lt_u(l152, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l26, l152, l153, host)?;
                                                                        l154 = 1i32;
                                                                        l155 = 0i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l156 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l156, 0u32, l154)?;
                                                                        ops::i32_store8(vm, 0, l156, 1u32, l155)?;
                                                                        s_i32_0 = l156;
                                                                    } else {
                                                                        l157 = 0i32;
                                                                        l158 = 2i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l159 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l159, 0u32, l157)?;
                                                                        ops::i32_store8(vm, 0, l159, 1u32, l158)?;
                                                                        s_i32_0 = l159;
                                                                    }
                                                                }
                                                                l160 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l160, 0u32)?;
                                                                'blk_39: {
                                                                    if s_i32_0 != 0 {
                                                                    } else {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l160, 1u32)?;
                                                                        l161 = s_i32_0;
                                                                    }
                                                                }
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l23, l136, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l135 = ops::i32_add(l135, 1i32);
                                                    continue 'blk_33;
                                                    break 'blk_33;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l50 = ops::i32_add(l50, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 2i64, host)?;
    l162 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l163 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
    'blk_40: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l164 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l165 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l166 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l167 = l168;
            l169 = 0i32;
            l170 = l163;
            s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
            l171 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
            l172 = s_i32_0;
            l173 = 0i32;
            'blk_41: {
                'blk_42: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l173, l172) != 0 {
                        break 'blk_41;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l171, ops::i32_mul(l173, 4i32)), 0u32)?;
                    l174 = s_i32_0;
                    'blk_43: {
                        s_i32_0 = ops::i32_load(vm, 0, l174, 12u32)?;
                        l175 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                        l176 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                        l177 = s_i32_0;
                        l178 = 0i32;
                        'blk_44: {
                            'blk_45: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l178, l177) != 0 {
                                    break 'blk_44;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                                l179 = s_i32_0;
                                'blk_46: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l167, l179, host)?;
                                    l167 = s_i32_0;
                                }
                                l178 = ops::i32_add(l178, 1i32);
                                continue 'blk_45;
                                break 'blk_45;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l174, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l164, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l174, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l165, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l174, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l166, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l174, 10u32)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                l169 = 1i32;
                            } else {
                            }
                        }
                    }
                    l173 = ops::i32_add(l173, 1i32);
                    continue 'blk_42;
                    break 'blk_42;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l164, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l5, host)?;
            l180 = s_i32_0;
            vm.deduct_1(host)?;
            l181 = 0i32;
            l182 = 0i32;
            l183 = 1i32;
            l184 = l169;
            l185 = 1i32;
            l186 = 1i32;
            l187 = 0i64;
            l188 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l189 = s_i32_1;
            ops::i64_store(vm, 0, l189, 0u32, l187)?;
            ops::i64_store(vm, 0, l189, 8u32, l188)?;
            l190 = l189;
            l191 = l5;
            l192 = l1;
            l193 = l167;
            l194 = l180;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l165, host)?;
            l195 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l166, host)?;
            l196 = s_i32_1;
            l197 = l163;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l198 = s_i32_1;
            ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
            ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
            l199 = l198;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l200 = s_i32_1;
            ops::i32_store8(vm, 0, l200, 0u32, l181)?;
            ops::i32_store8(vm, 0, l200, 1u32, l182)?;
            ops::i32_store8(vm, 0, l200, 2u32, l183)?;
            ops::i32_store8(vm, 0, l200, 3u32, l184)?;
            ops::i32_store8(vm, 0, l200, 4u32, l185)?;
            ops::i32_store8(vm, 0, l200, 5u32, l186)?;
            ops::i32_store(vm, 0, l200, 8u32, l190)?;
            ops::i32_store(vm, 0, l200, 12u32, l191)?;
            ops::i32_store(vm, 0, l200, 16u32, l192)?;
            ops::i32_store(vm, 0, l200, 20u32, l193)?;
            ops::i32_store(vm, 0, l200, 24u32, l194)?;
            ops::i32_store(vm, 0, l200, 28u32, l195)?;
            ops::i32_store(vm, 0, l200, 32u32, l196)?;
            ops::i32_store(vm, 0, l200, 36u32, l197)?;
            ops::i32_store(vm, 0, l200, 40u32, l199)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l162, l200, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l23, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l201 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l201, 4u32)?;
    'blk_48: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l202 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l203 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l204 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l206 = s_i32_0;
            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
            ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
            l205 = l206;
            l207 = 0i32;
            l208 = l201;
            s_i32_0 = ops::i32_load(vm, 0, l208, 0u32)?;
            l209 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l208, 4u32)?;
            vm.deduct_1(host)?;
            l210 = s_i32_0;
            l211 = 0i32;
            'blk_49: {
                'blk_50: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l211, l210) != 0 {
                        break 'blk_49;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l209, ops::i32_mul(l211, 4i32)), 0u32)?;
                    l212 = s_i32_0;
                    'blk_51: {
                        s_i32_0 = ops::i32_load(vm, 0, l212, 12u32)?;
                        l213 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l213, 0u32)?;
                        l214 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l213, 4u32)?;
                        l215 = s_i32_0;
                        l216 = 0i32;
                        'blk_52: {
                            'blk_53: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l216, l215) != 0 {
                                    break 'blk_52;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l214, ops::i32_mul(l216, 4i32)), 0u32)?;
                                l217 = s_i32_0;
                                'blk_54: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l205, l217, host)?;
                                    l205 = s_i32_0;
                                }
                                l216 = ops::i32_add(l216, 1i32);
                                continue 'blk_53;
                                break 'blk_53;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l212, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l202, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l212, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l203, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l212, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l204, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l212, 10u32)?;
                        'blk_55: {
                            if s_i32_0 != 0 {
                                l207 = 1i32;
                            } else {
                            }
                        }
                    }
                    l211 = ops::i32_add(l211, 1i32);
                    continue 'blk_50;
                    break 'blk_50;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l202, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l5, host)?;
            l218 = s_i32_0;
            l219 = 1i32;
            l220 = 0i32;
            l221 = 1i32;
            l222 = l207;
            l223 = 1i32;
            l224 = 1i32;
            l225 = 0i64;
            l226 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l227 = s_i32_1;
            ops::i64_store(vm, 0, l227, 0u32, l225)?;
            ops::i64_store(vm, 0, l227, 8u32, l226)?;
            l228 = l227;
            l229 = l5;
            l230 = l1;
            l231 = l205;
            l232 = l218;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l203, host)?;
            l233 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l204, host)?;
            l234 = s_i32_1;
            l235 = l201;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l236 = s_i32_1;
            ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
            ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
            l237 = l236;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l238 = s_i32_1;
            ops::i32_store8(vm, 0, l238, 0u32, l219)?;
            ops::i32_store8(vm, 0, l238, 1u32, l220)?;
            ops::i32_store8(vm, 0, l238, 2u32, l221)?;
            ops::i32_store8(vm, 0, l238, 3u32, l222)?;
            ops::i32_store8(vm, 0, l238, 4u32, l223)?;
            ops::i32_store8(vm, 0, l238, 5u32, l224)?;
            ops::i32_store(vm, 0, l238, 8u32, l228)?;
            ops::i32_store(vm, 0, l238, 12u32, l229)?;
            ops::i32_store(vm, 0, l238, 16u32, l230)?;
            ops::i32_store(vm, 0, l238, 20u32, l231)?;
            ops::i32_store(vm, 0, l238, 24u32, l232)?;
            ops::i32_store(vm, 0, l238, 28u32, l233)?;
            ops::i32_store(vm, 0, l238, 32u32, l234)?;
            ops::i32_store(vm, 0, l238, 36u32, l235)?;
            ops::i32_store(vm, 0, l238, 40u32, l237)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l162, l238, host)?;
        } else {
        }
    }
    l239 = l4;
    l240 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l162, host)?;
    l241 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
    ops::i32_store(vm, 0, l242, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l242, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
    l243 = l242;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l244 = s_i32_0;
    ops::i32_store(vm, 0, l244, 0u32, l239)?;
    ops::i32_store8(vm, 0, l244, 4u32, l240)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l244, 8u32, l241)?;
    ops::i32_store(vm, 0, l244, 12u32, l243)?;
    l245 = l244;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l245);
    }

    #[inline(never)]
    pub fn f_9221547ff8c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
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
            ops::i32_store(vm, 0, l14, 0u32, l8)?;
            ops::i32_store8(vm, 0, l14, 4u32, l9)?;
            ops::i32_store8(vm, 0, l14, 5u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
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
                l21 = 1114758i64;
                l22 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l23 = s_i32_2;
                ops::i64_store(vm, 0, l23, 0u32, l21)?;
                ops::i64_store(vm, 0, l23, 8u32, l22)?;
                s_i32_4 = ops::i32_load(vm, 0, l20, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_4, host)?;
                l24 = 1114112i64;
                l25 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l26 = s_i32_6;
                ops::i64_store(vm, 0, l26, 0u32, l24)?;
                ops::i64_store(vm, 0, l26, 8u32, l25)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l3, 1i32, l23, 1i32, s_i32_4, 0i32, l26, host)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l28 = l3;
                        l29 = 0i32;
                        l30 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l31 = s_i32_0;
                        ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                        ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                        l32 = l31;
                        s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, l28)?;
                        ops::i32_store8(vm, 0, l34, 4u32, l29)?;
                        ops::i32_store8(vm, 0, l34, 5u32, l30)?;
                        ops::i32_store(vm, 0, l34, 8u32, l32)?;
                        ops::i32_store(vm, 0, l34, 12u32, l33)?;
                        l35 = l34;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l35);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l41, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l41, host)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                                    l3 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l43 = l3;
                                            l44 = 0i32;
                                            l45 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l46 = s_i32_0;
                                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                            l47 = l46;
                                            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                                            l48 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l49 = s_i32_0;
                                            ops::i32_store(vm, 0, l49, 0u32, l43)?;
                                            ops::i32_store8(vm, 0, l49, 4u32, l44)?;
                                            ops::i32_store8(vm, 0, l49, 5u32, l45)?;
                                            ops::i32_store(vm, 0, l49, 8u32, l47)?;
                                            ops::i32_store(vm, 0, l49, 12u32, l48)?;
                                            l50 = l49;
                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                            return Ok(l50);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                            l51 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l51, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l42, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                                    s_i32_0 = ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l52 = l3;
                                                    l53 = 1i32;
                                                    l54 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                                                    l55 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                                    l57 = l56;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l58 = s_i32_0;
                                                    ops::i32_store(vm, 0, l58, 0u32, l52)?;
                                                    ops::i32_store8(vm, 0, l58, 4u32, l53)?;
                                                    ops::i32_store8(vm, 0, l58, 5u32, l54)?;
                                                    ops::i32_store(vm, 0, l58, 8u32, l55)?;
                                                    ops::i32_store(vm, 0, l58, 12u32, l57)?;
                                                    l59 = l58;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l59);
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
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l60 = l3;
    l61 = 1i32;
    l62 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, l60)?;
    ops::i32_store8(vm, 0, l67, 4u32, l61)?;
    ops::i32_store8(vm, 0, l67, 5u32, l62)?;
    ops::i32_store(vm, 0, l67, 8u32, l64)?;
    ops::i32_store(vm, 0, l67, 12u32, l66)?;
    l68 = l67;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_d557e1326ce7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l0;
            l6 = 1i32;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l10, l2, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l13;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l20 = l13;
            l21 = 1i32;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l20)?;
            ops::i32_store8(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l24);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, l19, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l10, l26, l1, host)?;
    l27 = s_i32_0;
    l28 = l13;
    l29 = 1i32;
    l30 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, l28)?;
    ops::i32_store8(vm, 0, l31, 4u32, l29)?;
    ops::i32_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_a5e111494bf6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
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
    let mut l78: i32 = 0i32;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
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
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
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
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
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
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
    let mut l222: i32 = 0i32;
    let mut l223: i64 = 0i64;
    let mut l224: i64 = 0i64;
    let mut l225: i32 = 0i32;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = 1116692i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, 128i64, host)?;
    l8 = s_i32_0;
    l9 = 68i64;
    l10 = 1i32;
    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l8, l9, l10, host)?;
            l11 = 1i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
            ops::i32_store8(vm, 0, l13, 1u32, l12)?;
            s_i32_0 = l13;
        } else {
            l14 = 0i32;
            l15 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
            ops::i32_store8(vm, 0, l16, 1u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 1u32)?;
            l18 = s_i32_0;
        }
    }
    l19 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l21 = s_i32_0;
    l22 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l22, l21) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
            l23 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
                l24 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                'blk_6: {
                    if ops::i32_ne(l24, s_i32_1) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l24, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l25 = ops::i64_sub(ops::i64_extend_i32_u(l24), 2512i64);
                        l26 = l25;
                        s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l27 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l8, l26, host)?;
                                l28 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l29 = s_i32_0;
                                ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                                ops::i32_store8(vm, 0, l29, 1u32, l28)?;
                                s_i32_0 = l29;
                            } else {
                                l30 = 0i32;
                                l31 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l32 = s_i32_0;
                                ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                                ops::i32_store8(vm, 0, l32, 1u32, l31)?;
                                s_i32_0 = l32;
                            }
                        }
                        l33 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l33, 1u32)?;
                                l34 = s_i32_0;
                                s_i32_0 = l34;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l35 = s_i32_0;
                        'blk_10: {
                            if ops::i32_eqz(l35) != 0 {
                                l36 = l25;
                                l37 = 1i32;
                                s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l8, l36, l37, host)?;
                                        l38 = 1i32;
                                        l39 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l40 = s_i32_0;
                                        ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                                        ops::i32_store8(vm, 0, l40, 1u32, l39)?;
                                        s_i32_0 = l40;
                                    } else {
                                        l41 = 0i32;
                                        l42 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l43 = s_i32_0;
                                        ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                                        ops::i32_store8(vm, 0, l43, 1u32, l42)?;
                                        s_i32_0 = l43;
                                    }
                                }
                                l44 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l44, 1u32)?;
                                        l45 = s_i32_0;
                                    }
                                }
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l23, host)?;
                            } else {
                            }
                        }
                        'blk_13: {
                            if ops::i32_eq(l24, 2535i32) != 0 {
                                l46 = 24i64;
                                s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                'blk_14: {
                                    if ops::i64_lt_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l47 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l8, l46, host)?;
                                        l48 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l49 = s_i32_0;
                                        ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                        ops::i32_store8(vm, 0, l49, 1u32, l48)?;
                                        s_i32_0 = l49;
                                    } else {
                                        l50 = 0i32;
                                        l51 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l52 = s_i32_0;
                                        ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                                        ops::i32_store8(vm, 0, l52, 1u32, l51)?;
                                        s_i32_0 = l52;
                                    }
                                }
                                l53 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l53, 1u32)?;
                                        l54 = s_i32_0;
                                        s_i32_0 = l54;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                l55 = s_i32_0;
                                'blk_16: {
                                    if ops::i32_eqz(l55) != 0 {
                                        l56 = 24i64;
                                        l57 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                        'blk_17: {
                                            if ops::i64_lt_u(l56, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l8, l56, l57, host)?;
                                                l58 = 1i32;
                                                l59 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l60 = s_i32_0;
                                                ops::i32_store8(vm, 0, l60, 0u32, l58)?;
                                                ops::i32_store8(vm, 0, l60, 1u32, l59)?;
                                                s_i32_0 = l60;
                                            } else {
                                                l61 = 0i32;
                                                l62 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l63 = s_i32_0;
                                                ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                                ops::i32_store8(vm, 0, l63, 1u32, l62)?;
                                                s_i32_0 = l63;
                                            }
                                        }
                                        l64 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l64, 1u32)?;
                                                l65 = s_i32_0;
                                            }
                                        }
                                        l66 = 1116648i64;
                                        l67 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l68 = s_i32_1;
                                        ops::i64_store(vm, 0, l68, 0u32, l66)?;
                                        ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l68, host)?;
                                    } else {
                                    }
                                }
                            } else {
                                'blk_19: {
                                    if ops::i32_eq(l24, 2536i32) != 0 {
                                        l69 = 23i64;
                                        s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                        'blk_20: {
                                            if ops::i64_lt_u(l69, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l70 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l8, l69, host)?;
                                                l71 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l72 = s_i32_0;
                                                ops::i32_store8(vm, 0, l72, 0u32, l70)?;
                                                ops::i32_store8(vm, 0, l72, 1u32, l71)?;
                                                s_i32_0 = l72;
                                            } else {
                                                l73 = 0i32;
                                                l74 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l75 = s_i32_0;
                                                ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                                                ops::i32_store8(vm, 0, l75, 1u32, l74)?;
                                                s_i32_0 = l75;
                                            }
                                        }
                                        l76 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
                                        'blk_21: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l76, 1u32)?;
                                                l77 = s_i32_0;
                                                s_i32_0 = l77;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        l78 = s_i32_0;
                                        'blk_22: {
                                            if ops::i32_eqz(l78) != 0 {
                                                l79 = 23i64;
                                                l80 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                                'blk_23: {
                                                    if ops::i64_lt_u(l79, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l8, l79, l80, host)?;
                                                        l81 = 1i32;
                                                        l82 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l83 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l83, 0u32, l81)?;
                                                        ops::i32_store8(vm, 0, l83, 1u32, l82)?;
                                                        s_i32_0 = l83;
                                                    } else {
                                                        l84 = 0i32;
                                                        l85 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l86 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l86, 0u32, l84)?;
                                                        ops::i32_store8(vm, 0, l86, 1u32, l85)?;
                                                        s_i32_0 = l86;
                                                    }
                                                }
                                                l87 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
                                                'blk_24: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l87, 1u32)?;
                                                        l88 = s_i32_0;
                                                    }
                                                }
                                                l89 = 1116647i64;
                                                l90 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l91 = s_i32_1;
                                                ops::i64_store(vm, 0, l91, 0u32, l89)?;
                                                ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l91, host)?;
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
            }
            l22 = ops::i32_add(l22, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l92 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 512i64), host)?;
    l93 = s_i32_0;
    l94 = 1114671i64;
    l95 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l96 = s_i32_1;
    ops::i64_store(vm, 0, l96, 0u32, l94)?;
    ops::i64_store(vm, 0, l96, 8u32, l95)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l96, host)?;
    l97 = 1114387i64;
    l98 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l99 = s_i32_1;
    ops::i64_store(vm, 0, l99, 0u32, l97)?;
    ops::i64_store(vm, 0, l99, 8u32, l98)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l99, host)?;
    l100 = 1114387i64;
    l101 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l102 = s_i32_1;
    ops::i64_store(vm, 0, l102, 0u32, l100)?;
    ops::i64_store(vm, 0, l102, 8u32, l101)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l102, host)?;
    l103 = 1114723i64;
    l104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    l107 = 1114683i64;
    l108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i64_store(vm, 0, l109, 0u32, l107)?;
    ops::i64_store(vm, 0, l109, 8u32, l108)?;
    l110 = l109;
    l111 = 1114726i64;
    l112 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i64_store(vm, 0, l113, 0u32, l111)?;
    ops::i64_store(vm, 0, l113, 8u32, l112)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
    ops::i32_store(vm, 0, l115, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l115, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l115, 16u32, l106)?;
    ops::i32_store(vm, 0, l115, 20u32, l110)?;
    ops::i32_store(vm, 0, l115, 24u32, l114)?;
    l116 = l115;
    l117 = l92;
    s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
    l118 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
    l119 = s_i32_0;
    l120 = 0i32;
    'blk_25: {
        'blk_26: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l120, l119) != 0 {
                break 'blk_25;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l118, ops::i32_mul(l120, 4i32)), 0u32)?;
            l121 = s_i32_0;
            'blk_27: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
                l122 = s_i32_0;
                l123 = l116;
                s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                l124 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                l125 = s_i32_0;
                l126 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l126, l125) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l124, ops::i32_mul(l126, 4i32)), 0u32)?;
                        l127 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l3, l121, l127, host)?;
                            l128 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
                            'blk_31: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l129 = l3;
                                    l130 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                    l131 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l132 = s_i32_0;
                                    ops::i32_store(vm, 0, l132, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l132, 4u32, l130)?;
                                    ops::i32_store(vm, 0, l132, 8u32, l131)?;
                                    l133 = l132;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l133);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l128, 8u32)?;
                            l134 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l134, 0u32)?;
                            l135 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
                            l136 = s_i32_0;
                            l137 = 0i32;
                            'blk_32: {
                                'blk_33: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l137, l136) != 0 {
                                        break 'blk_32;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l135, ops::i32_mul(l137, 4i32)), 0u32)?;
                                    l138 = s_i32_0;
                                    'blk_34: {
                                        s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                        l139 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l139, host)?;
                                        'blk_35: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        l140 = 1114758i64;
                                        l141 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l142 = s_i32_2;
                                        ops::i64_store(vm, 0, l142, 0u32, l140)?;
                                        ops::i64_store(vm, 0, l142, 8u32, l141)?;
                                        s_i32_4 = ops::i32_load(vm, 0, l138, 0u32)?;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_4, host)?;
                                        l143 = 1114112i64;
                                        l144 = 0i64;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l145 = s_i32_6;
                                        ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                        ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, 1i32, l142, 1i32, s_i32_4, 0i32, l145, host)?;
                                        l146 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l146, 4u32)?;
                                        'blk_36: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l147 = l3;
                                                l148 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l146, 12u32)?;
                                                l149 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l150 = s_i32_0;
                                                ops::i32_store(vm, 0, l150, 0u32, l147)?;
                                                ops::i32_store8(vm, 0, l150, 4u32, l148)?;
                                                ops::i32_store(vm, 0, l150, 8u32, l149)?;
                                                l151 = l150;
                                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                return Ok(l151);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        'blk_37: {
                                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l3, l139, host)?;
                                        l152 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                        'blk_38: {
                                            if s_i32_0 != 0 {
                                                l153 = l3;
                                                l154 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
                                                l155 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l156 = s_i32_0;
                                                ops::i32_store(vm, 0, l156, 0u32, l153)?;
                                                ops::i32_store8(vm, 0, l156, 4u32, l154)?;
                                                ops::i32_store(vm, 0, l156, 8u32, l155)?;
                                                l157 = l156;
                                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                return Ok(l157);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l152, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                        'blk_39: {
                                            if s_i32_0 != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l152, 8u32)?;
                                        l158 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l158, host)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l158, host)?;
                                            }
                                        }
                                        'blk_41: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l158, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
                                        l159 = s_i32_0;
                                        l160 = 1114112i64;
                                        l161 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l162 = s_i32_2;
                                        ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                        ops::i64_store(vm, 0, l162, 8u32, l161)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l158, 0i64, l162, host)?;
                                        l163 = 1116039i64;
                                        l164 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l165 = s_i32_1;
                                        ops::i64_store(vm, 0, l165, 0u32, l163)?;
                                        ops::i64_store(vm, 0, l165, 8u32, l164)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, l165, host)?;
                                        'blk_42: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l166 = 1116039i64;
                                                l167 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l168 = s_i32_1;
                                                ops::i64_store(vm, 0, l168, 0u32, l166)?;
                                                ops::i64_store(vm, 0, l168, 8u32, l167)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l159, l168, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l159, l158, host)?;
                                                l169 = 1116040i64;
                                                l170 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l171 = s_i32_1;
                                                ops::i64_store(vm, 0, l171, 0u32, l169)?;
                                                ops::i64_store(vm, 0, l171, 8u32, l170)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l159, l171, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l159, l158, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l159, host)?;
                                        l172 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                        l173 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l173, 0u32)?;
                                        l174 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                                        l175 = s_i32_0;
                                        l176 = 0i32;
                                        'blk_43: {
                                            'blk_44: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l176, l175) != 0 {
                                                    break 'blk_43;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l174, ops::i32_mul(l176, 4i32)), 0u32)?;
                                                l177 = s_i32_0;
                                                'blk_45: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l177, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    l178 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l180 = s_i32_0;
                                                    ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                                                    ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                                                    l179 = l180;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l178, host)?;
                                                    'blk_46: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l3, l178, host)?;
                                                            l181 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
                                                            l3 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    l182 = l3;
                                                                    l183 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                                    l184 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l185 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l185, 0u32, l182)?;
                                                                    ops::i32_store8(vm, 0, l185, 4u32, l183)?;
                                                                    ops::i32_store(vm, 0, l185, 8u32, l184)?;
                                                                    l186 = l185;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l186);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                                            'blk_48: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_45;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                            l179 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l177, 12u32)?;
                                                            l187 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l188 = s_i32_0;
                                                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                                            ops::i32_store(vm, 0, l188, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l188, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l188, 16u32, l187)?;
                                                            l179 = l188;
                                                        }
                                                    }
                                                    l189 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                                                    l190 = ops::i64_extend_i32_u(s_i32_0);
                                                    l191 = 0i64;
                                                    'blk_49: {
                                                        'blk_50: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l191, l190)) != 0 {
                                                                break 'blk_49;
                                                            }
                                                            l192 = l191;
                                                            s_i32_1 = ops::i32_load(vm, 0, l122, 4u32)?;
                                                            'blk_51: {
                                                                if ops::i64_lt_u(l192, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l193 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l122, l192, host)?;
                                                                    l194 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l195 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l195, 0u32, l193)?;
                                                                    ops::i32_store(vm, 0, l195, 4u32, l194)?;
                                                                    s_i32_0 = l195;
                                                                } else {
                                                                    l196 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l197 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                                                                    ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                                                                    l198 = l197;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l199 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l199, 0u32, l196)?;
                                                                    ops::i32_store(vm, 0, l199, 4u32, l198)?;
                                                                    s_i32_0 = l199;
                                                                }
                                                            }
                                                            l200 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l200, 0u32)?;
                                                            'blk_52: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l200, 4u32)?;
                                                                    l201 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l201, l179, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            l202 = s_i32_0;
                                                            'blk_53: {
                                                                if l202 != 0 {
                                                                    l189 = 1i32;
                                                                    break 'blk_49;
                                                                } else {
                                                                }
                                                            }
                                                            l191 = ops::i64_add(l191, 1i64);
                                                            continue 'blk_50;
                                                            break 'blk_50;
                                                        }
                                                    }
                                                    'blk_54: {
                                                        if l189 != 0 {
                                                            break 'blk_45;
                                                        } else {
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l122, l179, host)?;
                                                    l203 = 1114626i64;
                                                    l204 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l205 = s_i32_1;
                                                    ops::i64_store(vm, 0, l205, 0u32, l203)?;
                                                    ops::i64_store(vm, 0, l205, 8u32, l204)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l205, host)?;
                                                    l206 = 1114422i64;
                                                    l207 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l208 = s_i32_1;
                                                    ops::i64_store(vm, 0, l208, 0u32, l206)?;
                                                    ops::i64_store(vm, 0, l208, 8u32, l207)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l208, host)?;
                                                    l209 = 1114387i64;
                                                    l210 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l211 = s_i32_1;
                                                    ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                                    ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l211, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l121, host)?;
                                                    l212 = l179;
                                                    s_i32_0 = ops::i32_load(vm, 0, l212, 0u32)?;
                                                    l213 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l212, 4u32)?;
                                                    l214 = s_i32_0;
                                                    l215 = 0i32;
                                                    'blk_55: {
                                                        'blk_56: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l215, l214) != 0 {
                                                                break 'blk_55;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l213, ops::i32_mul(l215, 4i32)), 0u32)?;
                                                            l216 = s_i32_0;
                                                            'blk_57: {
                                                                l217 = 1114424i64;
                                                                l218 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l219 = s_i32_1;
                                                                ops::i64_store(vm, 0, l219, 0u32, l217)?;
                                                                ops::i64_store(vm, 0, l219, 8u32, l218)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l219, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l216, host)?;
                                                            }
                                                            l215 = ops::i32_add(l215, 1i32);
                                                            continue 'blk_56;
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l220 = 1114423i64;
                                                    l221 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l222 = s_i32_1;
                                                    ops::i64_store(vm, 0, l222, 0u32, l220)?;
                                                    ops::i64_store(vm, 0, l222, 8u32, l221)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l222, host)?;
                                                    l223 = 1114424i64;
                                                    l224 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l225 = s_i32_1;
                                                    ops::i64_store(vm, 0, l225, 0u32, l223)?;
                                                    ops::i64_store(vm, 0, l225, 8u32, l224)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l225, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l93, l172, host)?;
                                                    l226 = 1114627i64;
                                                    l227 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l228 = s_i32_1;
                                                    ops::i64_store(vm, 0, l228, 0u32, l226)?;
                                                    ops::i64_store(vm, 0, l228, 8u32, l227)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l228, host)?;
                                                }
                                                l176 = ops::i32_add(l176, 1i32);
                                                continue 'blk_44;
                                                break 'blk_44;
                                            }
                                        }
                                    }
                                    l137 = ops::i32_add(l137, 1i32);
                                    continue 'blk_33;
                                    break 'blk_33;
                                }
                            }
                        }
                        l126 = ops::i32_add(l126, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
            }
            l120 = ops::i32_add(l120, 1i32);
            continue 'blk_26;
            break 'blk_26;
        }
    }
    l229 = 1114672i64;
    l230 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l231 = s_i32_1;
    ops::i64_store(vm, 0, l231, 0u32, l229)?;
    ops::i64_store(vm, 0, l231, 8u32, l230)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l93, l231, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l93, l1, host)?;
    l232 = l3;
    l233 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l93, host)?;
    l234 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l235 = s_i32_0;
    ops::i32_store(vm, 0, l235, 0u32, l232)?;
    ops::i32_store8(vm, 0, l235, 4u32, l233)?;
    ops::i32_store(vm, 0, l235, 8u32, l234)?;
    l236 = l235;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l236);
    }

    #[inline(never)]
    pub fn f_a0ec23cdcd85(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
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
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    l3 = 1116304i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    l9 = 1116315i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l11, host)?;
    l12 = 1114630i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l14, host)?;
    l15 = 1114428i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l17, host)?;
    l18 = 1116688i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l20, host)?;
    l21 = 2228427i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l23, host)?;
    l24 = 1114382i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l26, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l27, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l28 = 1114383i64;
    l29 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l30 = s_i32_1;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l30, host)?;
    l31 = 1116317i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l33, host)?;
    l34 = 1116688i64;
    l35 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l36 = s_i32_1;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l36, host)?;
    l37 = 2228427i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l39, host)?;
    l40 = 1114382i64;
    l41 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_1;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l42, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l43, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l43, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l44 = 1114383i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l46, host)?;
    l47 = 1116323i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l49, host)?;
    l50 = 1114367i64;
    l51 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l52 = s_i32_1;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l52, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l53 = 1114382i64;
            l54 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_1;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l55, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l56 = 1114367i64;
            l57 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_1;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l58, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l0, host)?;
    l59 = 1116314i64;
    l60 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l61 = s_i32_1;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l61, host)?;
    l62 = 1114428i64;
    l63 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_1;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l64, host)?;
    l65 = 1114382i64;
    l66 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l67 = s_i32_1;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l67, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l68 = s_i32_1;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l68, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l68, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l68, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l68, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l68, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l68, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l69 = 1114383i64;
    l70 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l71 = s_i32_1;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l71, host)?;
    l72 = 1116324i64;
    l73 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_1;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l74, host)?;
    l75 = 1116316i64;
    l76 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_1;
    ops::i64_store(vm, 0, l77, 0u32, l75)?;
    ops::i64_store(vm, 0, l77, 8u32, l76)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l77, host)?;
    l78 = 1116305i64;
    l79 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l80 = s_i32_1;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l80, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l81 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_f93c03eaccf9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l6 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 28u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l12, host)?;
                l7 = s_i32_0;
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l13 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l13, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l19, host)?;
                l14 = s_i32_0;
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 3u32)?;
    l20 = s_i32_0;
    l21 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 3u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l20 = 1i32;
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l25, 36u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l25, 20u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                l28 = s_i32_0;
                l29 = 0i32;
                'blk_11: {
                    'blk_12: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l29, l28) != 0 {
                            break 'blk_11;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                        l30 = s_i32_0;
                        'blk_13: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l30, host)?;
                            l4 = s_i32_0;
                        }
                        l29 = ops::i32_add(l29, 1i32);
                        continue 'blk_12;
                        break 'blk_12;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l25, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l25, 28u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_0;
                l34 = 0i32;
                'blk_14: {
                    'blk_15: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l34, l33) != 0 {
                            break 'blk_14;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
                        l35 = s_i32_0;
                        'blk_16: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l35, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l35, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l35, host)?;
                                } else {
                                }
                            }
                        }
                        l34 = ops::i32_add(l34, 1i32);
                        continue 'blk_15;
                        break 'blk_15;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 32u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_18;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_20: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l40, host)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l40, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l13, l40, host)?;
                                } else {
                                }
                            }
                        }
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
    l43 = s_i32_0;
    l44 = l20;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l49 = s_i32_0;
    l50 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
    l57 = s_i32_0;
    ops::i32_store8(vm, 0, l57, 0u32, l41)?;
    ops::i32_store8(vm, 0, l57, 1u32, l42)?;
    ops::i32_store8(vm, 0, l57, 2u32, l43)?;
    ops::i32_store8(vm, 0, l57, 3u32, l44)?;
    ops::i32_store8(vm, 0, l57, 4u32, l45)?;
    ops::i32_store8(vm, 0, l57, 5u32, l46)?;
    ops::i32_store(vm, 0, l57, 8u32, l47)?;
    ops::i32_store(vm, 0, l57, 12u32, l48)?;
    ops::i32_store(vm, 0, l57, 16u32, l49)?;
    ops::i32_store(vm, 0, l57, 20u32, l50)?;
    ops::i32_store(vm, 0, l57, 24u32, l51)?;
    ops::i32_store(vm, 0, l57, 28u32, l52)?;
    ops::i32_store(vm, 0, l57, 32u32, l53)?;
    ops::i32_store(vm, 0, l57, 36u32, l54)?;
    ops::i32_store(vm, 0, l57, 40u32, l56)?;
    l58 = l57;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_ed340f9c5d3d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l8, 2577i32) != 0 {
                    l9 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l9);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_8: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l8, 270i32) != 0 {
                    l10 = 1114382i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = 1114383i64;
                    l14 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_3;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l12, l15, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l16 = 1114372i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114373i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_3;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, l18, l21, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_13;
                            }
                            l22 = 1114112i64;
                            l23 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l24 = s_i32_2;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l24, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l25 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l25, 204i32) != 0 {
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
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l26 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_9349aa4c0ed1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l6, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, 0i64, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 2240i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, ops::i64_sub(l6, 1i64), l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 2241i32) != 0 {
            l14 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
    l15 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, l15, host)?;
    l16 = s_i64_0;
    l17 = ops::i64_sub(l6, 1i64);
    'blk_4: {
        if ops::i64_gt_u(l16, l17) != 0 {
            l18 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 24i64, host)?;
            l20 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l21, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l21, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l21, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l21, 20u32, 95i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, l21, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l0, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l20, host)?;
            l19 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, ops::i64_add(l6, 16i64), host)?;
    l22 = s_i32_0;
    l23 = 1116315i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l22, l25, host)?;
    s_i32_0 = l22;
    'blk_6: {
        if l1 != 0 {
            l26 = 1114629i64;
            l27 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_1;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_1 = l28;
        } else {
            l29 = 1114630i64;
            l30 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_1;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            s_i32_1 = l31;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, s_i32_1, host)?;
    l32 = l5;
    l33 = l15;
    l34 = l16;
    'blk_7: {
        if ops::i64_le_u(l33, l34) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            s_i32_0 = ops::i64_le_u(l34, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l35 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l32, l33, l34, host)?;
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
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l43 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, l43, host)?;
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, s_i32_1, host)?;
    l44 = l5;
    l45 = l16;
    l46 = l17;
    vm.deduct_1(host)?;
    'blk_10: {
        if ops::i64_le_u(l45, l46) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
            s_i32_0 = ops::i64_le_u(l46, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l47 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l44, l45, l46, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l47)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            s_i32_0 = l49;
        } else {
            l50 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l53 = s_i32_0;
            ops::i32_store8(vm, 0, l53, 0u32, l50)?;
            ops::i32_store(vm, 0, l53, 4u32, l52)?;
            s_i32_0 = l53;
        }
    }
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            l55 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, l55, host)?;
        } else {
        }
    }
    l56 = 1116316i64;
    l57 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l58 = s_i32_1;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l22, l58, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l22, host)?;
    l59 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_7f2a29a35584(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l5;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l6)?;
            ops::i32_store8(vm, 0, l15, 4u32, l7)?;
            ops::i32_store(vm, 0, l15, 8u32, l9)?;
            ops::i32_store8(vm, 0, l15, 12u32, l10)?;
            ops::i32_store(vm, 0, l15, 16u32, l12)?;
            ops::i32_store(vm, 0, l15, 20u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l5;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l21 = s_i32_0;
            l22 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l19)?;
            ops::i32_store8(vm, 0, l27, 4u32, l20)?;
            ops::i32_store(vm, 0, l27, 8u32, l21)?;
            ops::i32_store8(vm, 0, l27, 12u32, l22)?;
            ops::i32_store(vm, 0, l27, 16u32, l24)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l29 = l5;
            l30 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            l33 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l29)?;
            ops::i32_store8(vm, 0, l37, 4u32, l30)?;
            ops::i32_store(vm, 0, l37, 8u32, l32)?;
            ops::i32_store8(vm, 0, l37, 12u32, l33)?;
            ops::i32_store(vm, 0, l37, 16u32, l34)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 20u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l17, l2, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l40 = l5;
            l41 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l42 = s_i32_0;
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l40)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l48, 4u32, l41)?;
            ops::i32_store(vm, 0, l48, 8u32, l42)?;
            ops::i32_store8(vm, 0, l48, 12u32, l43)?;
            ops::i32_store(vm, 0, l48, 16u32, l45)?;
            ops::i32_store(vm, 0, l48, 20u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l50 = l5;
            l51 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l50)?;
            ops::i32_store8(vm, 0, l59, 4u32, l51)?;
            ops::i32_store(vm, 0, l59, 8u32, l53)?;
            ops::i32_store8(vm, 0, l59, 12u32, l54)?;
            ops::i32_store(vm, 0, l59, 16u32, l56)?;
            ops::i32_store(vm, 0, l59, 20u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
    l61 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l61, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l63 = 1114112i64;
            l64 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_2;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l62, 0i64, l65, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            l66 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l67 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, l1, host)?;
                    l69 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l70 = l5;
                            l71 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            l72 = s_i32_0;
                            l73 = 0i32;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, l70)?;
                            ops::i32_store8(vm, 0, l78, 4u32, l71)?;
                            ops::i32_store(vm, 0, l78, 8u32, l72)?;
                            ops::i32_store8(vm, 0, l78, 12u32, l73)?;
                            ops::i32_store(vm, 0, l78, 16u32, l75)?;
                            ops::i32_store(vm, 0, l78, 20u32, l77)?;
                            l79 = l78;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l79);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
                            'blk_11: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l81 = 1114112i64;
                                    l82 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l83 = s_i32_2;
                                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l80, 0i64, l83, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l66 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_13: {
                        if ops::i32_eqz(l66) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l5, l17, host)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l85 = l5;
                                    l86 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 12u32)?;
                                    l87 = s_i32_0;
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    l92 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, l85)?;
                                    ops::i32_store8(vm, 0, l93, 4u32, l86)?;
                                    ops::i32_store(vm, 0, l93, 8u32, l87)?;
                                    ops::i32_store8(vm, 0, l93, 12u32, l88)?;
                                    ops::i32_store(vm, 0, l93, 16u32, l90)?;
                                    ops::i32_store(vm, 0, l93, 20u32, l92)?;
                                    l94 = l93;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l94);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                            l67 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l17, l66, l67, l61, host)?;
            l61 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l17, l1, l61, l2, 0i32, host)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l96 = l5;
            l97 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            l100 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            l102 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            l104 = l103;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, l96)?;
            ops::i32_store8(vm, 0, l105, 4u32, l97)?;
            ops::i32_store(vm, 0, l105, 8u32, l99)?;
            ops::i32_store8(vm, 0, l105, 12u32, l100)?;
            ops::i32_store(vm, 0, l105, 16u32, l102)?;
            ops::i32_store(vm, 0, l105, 20u32, l104)?;
            l106 = l105;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l106);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
    l109 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
    l110 = s_i32_0;
    l111 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l111, l110) != 0 {
                break 'blk_16;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l109, ops::i32_mul(l111, 4i32)), 0u32)?;
            l112 = s_i32_0;
            'blk_18: {
                'blk_19: {
                    if ops::i32_eqz(l2) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l112, 8u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_20: {
                    if s_i32_0 != 0 {
                        break 'blk_18;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 18usize, 24i64, host)?;
                l113 = s_i32_0;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                l114 = s_i32_1;
                ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                ops::i32_store(vm, 0, l114, 4u32, 10i32)?;
                ops::i32_store(vm, 0, l114, 8u32, 10i32)?;
                ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                ops::i64_store(vm, 0, l114, 16u32, 7232614358460819236i64)?;
                ops::i32_store8(vm, 0, l114, 24u32, 99i32)?;
                ops::i32_store8(vm, 0, l114, 25u32, 95i32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l113, l114, host)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l17, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l113, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l113, host)?;
                l115 = s_i32_0;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 8u32)?;
                l116 = s_i32_1;
                l117 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 9u32)?;
                l118 = s_i32_1;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 10u32)?;
                l119 = s_i32_1;
                l120 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 9u32)?;
                l121 = s_i32_1;
                l122 = l1;
                l123 = l115;
                l124 = l115;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l125 = s_i32_1;
                ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                ops::i32_store(vm, 0, l125, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 16u32, l124)?;
                l126 = l125;
                s_i32_1 = ops::i32_load(vm, 0, l112, 12u32)?;
                l127 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 16u32)?;
                l128 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 20u32)?;
                l129 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 24u32)?;
                l130 = s_i32_1;
                l131 = l112;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l132 = s_i32_1;
                ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 16u32, l131)?;
                l133 = l132;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l134 = s_i32_1;
                ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                l135 = l134;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l136 = s_i32_1;
                ops::i32_store8(vm, 0, l136, 0u32, l116)?;
                ops::i32_store8(vm, 0, l136, 1u32, l117)?;
                ops::i32_store8(vm, 0, l136, 2u32, l118)?;
                ops::i32_store8(vm, 0, l136, 3u32, l119)?;
                ops::i32_store8(vm, 0, l136, 4u32, l120)?;
                ops::i32_store8(vm, 0, l136, 5u32, l121)?;
                ops::i32_store(vm, 0, l136, 8u32, l122)?;
                ops::i32_store(vm, 0, l136, 12u32, l123)?;
                ops::i32_store(vm, 0, l136, 16u32, l126)?;
                ops::i32_store(vm, 0, l136, 20u32, l127)?;
                ops::i32_store(vm, 0, l136, 24u32, l128)?;
                ops::i32_store(vm, 0, l136, 28u32, l129)?;
                ops::i32_store(vm, 0, l136, 32u32, l130)?;
                ops::i32_store(vm, 0, l136, 36u32, l133)?;
                ops::i32_store(vm, 0, l136, 40u32, l135)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l107, l136, host)?;
            }
            l111 = ops::i32_add(l111, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l137 = l5;
    l138 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
    l140 = l139;
    l141 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
    l143 = l142;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l107, host)?;
    l144 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l137)?;
    ops::i32_store8(vm, 0, l145, 4u32, l138)?;
    ops::i32_store(vm, 0, l145, 8u32, l140)?;
    ops::i32_store8(vm, 0, l145, 12u32, l141)?;
    ops::i32_store(vm, 0, l145, 16u32, l143)?;
    ops::i32_store(vm, 0, l145, 20u32, l144)?;
    l146 = l145;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_021a44b3256d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l35: i64 = 0i64;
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
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l6 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l14 = s_i32_0;
    l15 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l19, 28u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                l22 = s_i32_0;
                l23 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l23, l22) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                        l24 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l24, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l24, host)?;
                            l14 = s_i32_0;
                        }
                        l23 = ops::i32_add(l23, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 20u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l29, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l29, host)?;
                                    l8 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l29, host)?;
                                } else {
                                }
                            }
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 32u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_11: {
                    'blk_12: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_11;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_13: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l34, host)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l34, host)?;
                                    l12 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, l34, host)?;
                                } else {
                                }
                            }
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_12;
                        break 'blk_12;
                    }
                }
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l35 = 0i64;
    l36 = 0i64;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_17: {
                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_15;
            }
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_18;
                    }
                    l37 = l35;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l38 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l10, l37, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                            ops::i32_store(vm, 0, l40, 4u32, l39)?;
                            s_i32_0 = l40;
                        } else {
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                            s_i32_0 = l44;
                        }
                    }
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                            l46 = s_i32_0;
                            s_i32_0 = l46;
                        } else {
                            break 'blk_18;
                        }
                    }
                    l47 = s_i32_0;
                    l35 = ops::i64_add(l35, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l47, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            continue 'blk_19;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l47, host)?;
                    l6 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l47, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, s_i32_1, l2, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l49 = l48;
                            l50 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, l49)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                    l54 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                    l55 = s_i32_0;
                    l56 = 0i32;
                    'blk_24: {
                        'blk_25: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l56, l55) != 0 {
                                break 'blk_24;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l54, ops::i32_mul(l56, 4i32)), 0u32)?;
                            l57 = s_i32_0;
                            'blk_26: {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l57, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l57, 28u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                                l59 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                l60 = s_i32_0;
                                l61 = 0i32;
                                'blk_27: {
                                    'blk_28: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l61, l60) != 0 {
                                            break 'blk_27;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l59, ops::i32_mul(l61, 4i32)), 0u32)?;
                                        l62 = s_i32_0;
                                        'blk_29: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l62, host)?;
                                            l13 = s_i32_0;
                                        }
                                        l61 = ops::i32_add(l61, 1i32);
                                        continue 'blk_28;
                                        break 'blk_28;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l57, 20u32)?;
                                l63 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                l64 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                l65 = s_i32_0;
                                l66 = 0i32;
                                'blk_30: {
                                    'blk_31: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l66, l65) != 0 {
                                            break 'blk_30;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                                        l67 = s_i32_0;
                                        'blk_32: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l67, host)?;
                                            'blk_33: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l67, host)?;
                                                    l8 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l67, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l66 = ops::i32_add(l66, 1i32);
                                        continue 'blk_31;
                                        break 'blk_31;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l57, 32u32)?;
                                l68 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                l69 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                l70 = s_i32_0;
                                l71 = 0i32;
                                'blk_34: {
                                    'blk_35: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l71, l70) != 0 {
                                            break 'blk_34;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l69, ops::i32_mul(l71, 4i32)), 0u32)?;
                                        l72 = s_i32_0;
                                        'blk_36: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l72, host)?;
                                            'blk_37: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l72, host)?;
                                                    l12 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, l72, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l71 = ops::i32_add(l71, 1i32);
                                        continue 'blk_35;
                                        break 'blk_35;
                                    }
                                }
                            }
                            l56 = ops::i32_add(l56, 1i32);
                            continue 'blk_25;
                            break 'blk_25;
                        }
                    }
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_38: {
                if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l73 = l36;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_39: {
                        if ops::i64_lt_u(l73, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l74 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l11, l73, host)?;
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
                    'blk_40: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                            l84 = s_i32_0;
                            s_i32_0 = l84;
                        } else {
                            l85 = 0i64;
                            l86 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l87 = s_i32_0;
                            ops::i64_store(vm, 0, l87, 0u32, l85)?;
                            ops::i64_store(vm, 0, l87, 8u32, l86)?;
                            s_i32_0 = l87;
                        }
                    }
                    l88 = s_i32_0;
                    l36 = ops::i64_add(l36, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l4, l88, l2, l13, host)?;
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 4u32)?;
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l90 = l4;
                            l91 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            l93 = l92;
                            s_i32_0 = ops::i32_load(vm, 0, l89, 8u32)?;
                            l94 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store(vm, 0, l95, 0u32, l90)?;
                            ops::i32_store8(vm, 0, l95, 4u32, l91)?;
                            ops::i32_store(vm, 0, l95, 8u32, l93)?;
                            ops::i32_store(vm, 0, l95, 12u32, l94)?;
                            l96 = l95;
                            l97 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, l96)?;
                            ops::i32_store(vm, 0, l98, 4u32, l97)?;
                            l99 = l98;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l99);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 12u32)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l89, 16u32)?;
                            l100 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l100, host)?;
                            'blk_43: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l100, host)?;
                                    l8 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l100, host)?;
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l89, 20u32)?;
                            l101 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                            l102 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                            l103 = s_i32_0;
                            l104 = 0i32;
                            'blk_44: {
                                'blk_45: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l104, l103) != 0 {
                                        break 'blk_44;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l102, ops::i32_mul(l104, 4i32)), 0u32)?;
                                    l105 = s_i32_0;
                                    'blk_46: {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l105, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, l105, 28u32)?;
                                        l106 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l106, 0u32)?;
                                        l107 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                                        l108 = s_i32_0;
                                        l109 = 0i32;
                                        'blk_47: {
                                            'blk_48: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l109, l108) != 0 {
                                                    break 'blk_47;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l107, ops::i32_mul(l109, 4i32)), 0u32)?;
                                                l110 = s_i32_0;
                                                'blk_49: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l110, host)?;
                                                    l13 = s_i32_0;
                                                }
                                                l109 = ops::i32_add(l109, 1i32);
                                                continue 'blk_48;
                                                break 'blk_48;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l105, 20u32)?;
                                        l111 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                        l113 = s_i32_0;
                                        l114 = 0i32;
                                        'blk_50: {
                                            'blk_51: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l114, l113) != 0 {
                                                    break 'blk_50;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l112, ops::i32_mul(l114, 4i32)), 0u32)?;
                                                l115 = s_i32_0;
                                                'blk_52: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l115, host)?;
                                                    'blk_53: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, l115, host)?;
                                                            l8 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l115, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l114 = ops::i32_add(l114, 1i32);
                                                continue 'blk_51;
                                                break 'blk_51;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l105, 32u32)?;
                                        l116 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
                                        l117 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                                        l118 = s_i32_0;
                                        l119 = 0i32;
                                        'blk_54: {
                                            'blk_55: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l119, l118) != 0 {
                                                    break 'blk_54;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l117, ops::i32_mul(l119, 4i32)), 0u32)?;
                                                l120 = s_i32_0;
                                                'blk_56: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l120, host)?;
                                                    'blk_57: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l120, host)?;
                                                            l12 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, l120, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l119 = ops::i32_add(l119, 1i32);
                                                continue 'blk_55;
                                                break 'blk_55;
                                            }
                                        }
                                    }
                                    l104 = ops::i32_add(l104, 1i32);
                                    continue 'blk_45;
                                    break 'blk_45;
                                }
                            }
                        }
                    }
                } else {
                }
            }
            continue 'blk_16;
            break 'blk_16;
        }
    }
    l121 = l4;
    l122 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l5, host)?;
    l123 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
    l125 = l124;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, l121)?;
    ops::i32_store8(vm, 0, l126, 4u32, l122)?;
    ops::i32_store(vm, 0, l126, 8u32, l123)?;
    ops::i32_store(vm, 0, l126, 12u32, l125)?;
    l127 = l126;
    l128 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, l127)?;
    ops::i32_store(vm, 0, l129, 4u32, l128)?;
    l130 = l129;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l130);
    }

    #[inline(never)]
    pub fn f_90bb2b4df63e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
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
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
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
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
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
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l31 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, 0i32, l31, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l34 = s_i32_0;
    l35 = 0i64;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l35, l31)) != 0 {
                break 'blk_10;
            }
            l36 = -1i64;
            l37 = 0i64;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l37, l31)) != 0 {
                        break 'blk_12;
                    }
                    l38 = l37;
                    s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l38, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l39 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l38, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l41, 1u32, l40)?;
                            s_i32_0 = l41;
                        } else {
                            l42 = 0i32;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l43)?;
                            s_i32_0 = l44;
                        }
                    }
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 1u32)?;
                            l46 = s_i32_0;
                            s_i32_0 = l46;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l47 = s_i32_0;
                    'blk_16: {
                        if ops::i32_eqz(l47) != 0 {
                            l48 = 1i32;
                            l49 = l32;
                            l50 = l37;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l50, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l51 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l49, l50, host)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                    s_i32_0 = l53;
                                } else {
                                    l54 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store8(vm, 0, l57, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                    s_i32_0 = l57;
                                }
                            }
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                    l59 = s_i32_0;
                                    l60 = l59;
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                                    l61 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                    l62 = s_i32_0;
                                    l63 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l63, l62) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 8i32)), 0u32)?;
                                            l64 = s_i64_0;
                                            'blk_21: {
                                                l65 = l64;
                                                s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                                                'blk_22: {
                                                    if ops::i64_lt_u(l65, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l66 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l65, host)?;
                                                        l67 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l68 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                                                        ops::i32_store8(vm, 0, l68, 1u32, l67)?;
                                                        s_i32_0 = l68;
                                                    } else {
                                                        l69 = 0i32;
                                                        l70 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l71 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                                        ops::i32_store8(vm, 0, l71, 1u32, l70)?;
                                                        s_i32_0 = l71;
                                                    }
                                                }
                                                l72 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                                'blk_23: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l72, 1u32)?;
                                                        l73 = s_i32_0;
                                                        s_i32_0 = l73;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l74 = s_i32_0;
                                                'blk_24: {
                                                    if ops::i32_eqz(l74) != 0 {
                                                        l48 = 0i32;
                                                        break 'blk_19;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l63 = ops::i32_add(l63, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_25: {
                                if l48 != 0 {
                                    l36 = l37;
                                    break 'blk_12;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l37 = ops::i64_add(l37, 1i64);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            'blk_26: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    l75 = 0i64;
                    'blk_27: {
                        'blk_28: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l75, l31)) != 0 {
                                break 'blk_27;
                            }
                            l76 = l75;
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            'blk_29: {
                                if ops::i64_lt_u(l76, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l77 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l76, host)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store8(vm, 0, l79, 0u32, l77)?;
                                    ops::i32_store8(vm, 0, l79, 1u32, l78)?;
                                    s_i32_0 = l79;
                                } else {
                                    l80 = 0i32;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l82, 1u32, l81)?;
                                    s_i32_0 = l82;
                                }
                            }
                            l83 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 1u32)?;
                                    l84 = s_i32_0;
                                    s_i32_0 = l84;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l85 = s_i32_0;
                            l86 = l30;
                            l87 = l75;
                            s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                            'blk_31: {
                                if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l86, l87, host)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                    s_i32_0 = l90;
                                } else {
                                    l91 = 0i32;
                                    l92 = 0i32;
                                    l93 = 0i32;
                                    l94 = 0i32;
                                    l95 = 0i32;
                                    l96 = 0i32;
                                    l97 = 0i32;
                                    l98 = 0i64;
                                    l99 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l100 = s_i32_0;
                                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                    l101 = l100;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    l103 = l102;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    l105 = l104;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    l107 = l106;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                    l109 = l108;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                                    l111 = l110;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                    l113 = l112;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l114 = s_i32_0;
                                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                                    l115 = l114;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l116 = s_i32_0;
                                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                    l117 = l116;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i32_store8(vm, 0, l118, 0u32, l92)?;
                                    ops::i32_store8(vm, 0, l118, 1u32, l93)?;
                                    ops::i32_store8(vm, 0, l118, 2u32, l94)?;
                                    ops::i32_store8(vm, 0, l118, 3u32, l95)?;
                                    ops::i32_store8(vm, 0, l118, 4u32, l96)?;
                                    ops::i32_store8(vm, 0, l118, 5u32, l97)?;
                                    ops::i32_store(vm, 0, l118, 8u32, l101)?;
                                    ops::i32_store(vm, 0, l118, 12u32, l103)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l118, 16u32, l105)?;
                                    ops::i32_store(vm, 0, l118, 20u32, l107)?;
                                    ops::i32_store(vm, 0, l118, 24u32, l109)?;
                                    ops::i32_store(vm, 0, l118, 28u32, l111)?;
                                    ops::i32_store(vm, 0, l118, 32u32, l113)?;
                                    ops::i32_store(vm, 0, l118, 36u32, l115)?;
                                    ops::i32_store(vm, 0, l118, 40u32, l117)?;
                                    l119 = l118;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store8(vm, 0, l120, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l120, 4u32, l119)?;
                                    s_i32_0 = l120;
                                }
                            }
                            l121 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                    l122 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l123 = s_i32_0;
                            'blk_33: {
                                if ops::i32_eqz(l85) != 0 {
                                    s_i32_0 = l123;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l36 = l75;
                                    break 'blk_27;
                                } else {
                                }
                            }
                            l75 = ops::i64_add(l75, 1i64);
                            continue 'blk_28;
                            break 'blk_28;
                        }
                    }
                } else {
                }
            }
            'blk_35: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    l124 = 0i64;
                    'blk_36: {
                        'blk_37: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l124, l31)) != 0 {
                                break 'blk_36;
                            }
                            l125 = l124;
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            'blk_38: {
                                if ops::i64_lt_u(l125, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l126 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l125, host)?;
                                    l127 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l128 = s_i32_0;
                                    ops::i32_store8(vm, 0, l128, 0u32, l126)?;
                                    ops::i32_store8(vm, 0, l128, 1u32, l127)?;
                                    s_i32_0 = l128;
                                } else {
                                    l129 = 0i32;
                                    l130 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l131, 1u32, l130)?;
                                    s_i32_0 = l131;
                                }
                            }
                            l132 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 1u32)?;
                                    l133 = s_i32_0;
                                    s_i32_0 = l133;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l134 = s_i32_0;
                            'blk_40: {
                                if ops::i32_eqz(l134) != 0 {
                                    l36 = l124;
                                    break 'blk_36;
                                } else {
                                }
                            }
                            l124 = ops::i64_add(l124, 1i64);
                            continue 'blk_37;
                            break 'blk_37;
                        }
                    }
                } else {
                }
            }
            'blk_41: {
                if ops::i64_eq(l36, -1i64) != 0 {
                    break 'blk_10;
                } else {
                }
            }
            l135 = l36;
            l136 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
            'blk_42: {
                if ops::i64_lt_u(l135, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l33, l135, l136, host)?;
                    l137 = 1i32;
                    l138 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l139 = s_i32_0;
                    ops::i32_store8(vm, 0, l139, 0u32, l137)?;
                    ops::i32_store8(vm, 0, l139, 1u32, l138)?;
                    s_i32_0 = l139;
                } else {
                    l140 = 0i32;
                    l141 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                    ops::i32_store8(vm, 0, l142, 1u32, l141)?;
                    s_i32_0 = l142;
                }
            }
            l143 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
            'blk_43: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l143, 1u32)?;
                    l144 = s_i32_0;
                }
            }
            l145 = l30;
            l146 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l145, 4u32)?;
            'blk_44: {
                if ops::i64_lt_u(l146, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l147 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l145, l146, host)?;
                    l148 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store8(vm, 0, l149, 0u32, l147)?;
                    ops::i32_store(vm, 0, l149, 4u32, l148)?;
                    s_i32_0 = l149;
                } else {
                    l150 = 0i32;
                    l151 = 0i32;
                    l152 = 0i32;
                    l153 = 0i32;
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i32;
                    l157 = 0i64;
                    l158 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l159 = s_i32_0;
                    ops::i64_store(vm, 0, l159, 0u32, l157)?;
                    ops::i64_store(vm, 0, l159, 8u32, l158)?;
                    l160 = l159;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                    ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                    l162 = l161;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    l164 = l163;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l165 = s_i32_0;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    l166 = l165;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                    l168 = l167;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    l172 = l171;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l173 = s_i32_0;
                    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                    l174 = l173;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l175 = s_i32_0;
                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                    l176 = l175;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store8(vm, 0, l177, 0u32, l151)?;
                    ops::i32_store8(vm, 0, l177, 1u32, l152)?;
                    ops::i32_store8(vm, 0, l177, 2u32, l153)?;
                    ops::i32_store8(vm, 0, l177, 3u32, l154)?;
                    ops::i32_store8(vm, 0, l177, 4u32, l155)?;
                    ops::i32_store8(vm, 0, l177, 5u32, l156)?;
                    ops::i32_store(vm, 0, l177, 8u32, l160)?;
                    ops::i32_store(vm, 0, l177, 12u32, l162)?;
                    ops::i32_store(vm, 0, l177, 16u32, l164)?;
                    ops::i32_store(vm, 0, l177, 20u32, l166)?;
                    ops::i32_store(vm, 0, l177, 24u32, l168)?;
                    ops::i32_store(vm, 0, l177, 28u32, l170)?;
                    ops::i32_store(vm, 0, l177, 32u32, l172)?;
                    ops::i32_store(vm, 0, l177, 36u32, l174)?;
                    ops::i32_store(vm, 0, l177, 40u32, l176)?;
                    l178 = l177;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l179 = s_i32_0;
                    ops::i32_store8(vm, 0, l179, 0u32, l150)?;
                    ops::i32_store(vm, 0, l179, 4u32, l178)?;
                    s_i32_0 = l179;
                }
            }
            l180 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l180, 0u32)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
                    l181 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l181, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l34, s_i32_1, host)?;
                } else {
                }
            }
            l35 = ops::i64_add(l35, 1i64);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l34, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l34, host)?;
    l182 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l182);
    }

    #[inline(never)]
    pub fn f_d018894c76ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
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
    l4 = 2228224i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 3342335i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l9, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = 1i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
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
    l17 = 1114698i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = 1114112i64;
    l21 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_6;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, l19, 1i32, l1, 0i32, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = l24;
            l26 = 0i32;
            l27 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 4u32, l26)?;
            ops::i32_store8(vm, 0, l29, 5u32, l27)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l35, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l36 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l36, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l36, host)?;
                        l37 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l38 = l24;
                                l39 = 0i32;
                                l40 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                l41 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l42 = s_i32_0;
                                ops::i32_store(vm, 0, l42, 0u32, l38)?;
                                ops::i32_store8(vm, 0, l42, 4u32, l39)?;
                                ops::i32_store8(vm, 0, l42, 5u32, l40)?;
                                ops::i32_store(vm, 0, l42, 8u32, l41)?;
                                l43 = l42;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l43);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l44 = l24;
                                l45 = 1i32;
                                l46 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l47 = s_i32_0;
                                ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                                ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                                l48 = l47;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l49 = s_i32_0;
                                ops::i32_store(vm, 0, l49, 0u32, l44)?;
                                ops::i32_store8(vm, 0, l49, 4u32, l45)?;
                                ops::i32_store8(vm, 0, l49, 5u32, l46)?;
                                ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                l50 = l49;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l50);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l35, 12u32)?;
                        l51 = 1114684i64;
                        l52 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l53 = s_i32_2;
                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l24, s_i32_1, l53, host)?;
                        l54 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l55 = l24;
                                l56 = 0i32;
                                l57 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l54, 12u32)?;
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l59 = s_i32_0;
                                ops::i32_store(vm, 0, l59, 0u32, l55)?;
                                ops::i32_store8(vm, 0, l59, 4u32, l56)?;
                                ops::i32_store8(vm, 0, l59, 5u32, l57)?;
                                ops::i32_store(vm, 0, l59, 8u32, l58)?;
                                l60 = l59;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l60);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l54, 8u32)?;
                        l61 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                        l62 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                        l63 = s_i32_0;
                        l64 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l64, l63) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                                l65 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l66 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l66, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l66, host)?;
                                            l67 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                                            l24 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l68 = l24;
                                                    l69 = 0i32;
                                                    l70 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                    l71 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l72 = s_i32_0;
                                                    ops::i32_store(vm, 0, l72, 0u32, l68)?;
                                                    ops::i32_store8(vm, 0, l72, 4u32, l69)?;
                                                    ops::i32_store8(vm, 0, l72, 5u32, l70)?;
                                                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                                                    l73 = l72;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l73);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                    l74 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                                    'blk_18: {
                                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                            l75 = 1114112i64;
                                                            l76 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l77 = s_i32_2;
                                                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l74, 0i64, l77, host)?;
                                                            l78 = 1114372i64;
                                                            l79 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l80 = s_i32_1;
                                                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                                                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l80, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l74, 0i64, host)?;
                                                            l81 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                                                            'blk_20: {
                                                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                                                                    l82 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                                                                    l74 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                                                                    l83 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l74, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l84 = l24;
                                                            l85 = 1i32;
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
                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                            return Ok(l90);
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
                                l64 = ops::i32_add(l64, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    } else {
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l91 = l24;
    l92 = 1i32;
    l93 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l96 = s_i32_0;
    ops::i32_store(vm, 0, l96, 0u32, l91)?;
    ops::i32_store8(vm, 0, l96, 4u32, l92)?;
    ops::i32_store8(vm, 0, l96, 5u32, l93)?;
    ops::i32_store(vm, 0, l96, 8u32, l95)?;
    l97 = l96;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_a8b7481f3a02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = 1114682i64;
    l7 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_3;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, l1, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114723i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    l17 = 1114683i64;
    l18 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    l21 = 1114726i64;
    l22 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 16u32, l16)?;
    ops::i32_store(vm, 0, l25, 20u32, l20)?;
    ops::i32_store(vm, 0, l25, 24u32, l24)?;
    l26 = l25;
    l27 = l26;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l10, l1, l31, host)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l10 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l33 = l10;
                        l34 = 0i32;
                        l35 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                        l36 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, l33)?;
                        ops::i32_store8(vm, 0, l37, 4u32, l34)?;
                        ops::i32_store8(vm, 0, l37, 5u32, l35)?;
                        ops::i32_store(vm, 0, l37, 8u32, l36)?;
                        l38 = l37;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l38);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                l40 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                l41 = s_i32_0;
                l42 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l42, l41) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                        l43 = s_i32_0;
                        'blk_9: {
                            s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l45 = l44;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l46 = l44;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l46);
                                } else {
                                }
                            }
                        }
                        l42 = ops::i32_add(l42, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l47 = l10;
    l48 = 1i32;
    l49 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    l51 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, l47)?;
    ops::i32_store8(vm, 0, l52, 4u32, l48)?;
    ops::i32_store8(vm, 0, l52, 5u32, l49)?;
    ops::i32_store(vm, 0, l52, 8u32, l51)?;
    l53 = l52;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_b582a55a6775_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114696i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    l9 = 1114682i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l7;
    let __t2 = l8;
    let __t3 = l12;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_b582a55a6775(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b582a55a6775_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c3eda34473ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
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
    let mut l101: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l2, 1i64) != 0 {
            l3 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, l0, host)?;
    l5 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_2;
            }
            l6 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                    ops::i32_store(vm, 0, l9, 4u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    l10 = 0i32;
                    l11 = 0i64;
                    l12 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = l13;
                    l15 = 0i64;
                    l16 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = 0i32;
                    l28 = 0i32;
                    l29 = 0i32;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l14)?;
                    ops::i32_store(vm, 0, l35, 4u32, l18)?;
                    ops::i32_store(vm, 0, l35, 8u32, l22)?;
                    ops::i32_store(vm, 0, l35, 12u32, l26)?;
                    ops::i32_store8(vm, 0, l35, 16u32, l27)?;
                    ops::i32_store8(vm, 0, l35, 17u32, l28)?;
                    ops::i32_store8(vm, 0, l35, 18u32, l29)?;
                    ops::i32_store8(vm, 0, l35, 19u32, l30)?;
                    ops::i32_store(vm, 0, l35, 20u32, l32)?;
                    ops::i32_store(vm, 0, l35, 24u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l10)?;
                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                    s_i32_0 = l37;
                }
            }
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                } else {
                    break 'blk_2;
                }
            }
            l40 = s_i32_0;
            l41 = l5;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l41, 0i64)) != 0 {
                        break 'blk_6;
                    }
                    l42 = ops::i64_sub(l41, 1i64);
                    l43 = l42;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l44 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l43, host)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                            s_i32_0 = l46;
                        } else {
                            l47 = 0i32;
                            l48 = 0i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            l52 = 0i64;
                            l53 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l54 = s_i32_0;
                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            l56 = 0i64;
                            l57 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i64_store(vm, 0, l58, 0u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            l60 = 0i64;
                            l61 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                            l63 = l62;
                            l64 = 0i32;
                            l65 = 0i32;
                            l66 = 0i32;
                            l67 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            l69 = l68;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            l71 = l70;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, l51)?;
                            ops::i32_store(vm, 0, l72, 4u32, l55)?;
                            ops::i32_store(vm, 0, l72, 8u32, l59)?;
                            ops::i32_store(vm, 0, l72, 12u32, l63)?;
                            ops::i32_store8(vm, 0, l72, 16u32, l64)?;
                            ops::i32_store8(vm, 0, l72, 17u32, l65)?;
                            ops::i32_store8(vm, 0, l72, 18u32, l66)?;
                            ops::i32_store8(vm, 0, l72, 19u32, l67)?;
                            ops::i32_store(vm, 0, l72, 20u32, l69)?;
                            ops::i32_store(vm, 0, l72, 24u32, l71)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store8(vm, 0, l74, 0u32, l47)?;
                            ops::i32_store(vm, 0, l74, 4u32, l73)?;
                            s_i32_0 = l74;
                        }
                    }
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                            l76 = s_i32_0;
                            s_i32_0 = l76;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l77 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 16u32)?;
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 16u32)?;
                    l79 = s_i32_0;
                    'blk_10: {
                        if l78 != 0 {
                            s_i32_0 = ops::i32_eqz(l79);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l78, l79) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l77, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l80 = s_i32_0;
                    'blk_13: {
                        if ops::i32_eqz(l80) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l81 = l41;
                    l82 = l77;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l81, l82, host)?;
                            l83 = 1i32;
                            l84 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                            ops::i32_store8(vm, 0, l85, 1u32, l84)?;
                            s_i32_0 = l85;
                        } else {
                            l86 = 0i32;
                            l87 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store8(vm, 0, l88, 0u32, l86)?;
                            ops::i32_store8(vm, 0, l88, 1u32, l87)?;
                            s_i32_0 = l88;
                        }
                    }
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l89, 1u32)?;
                            l90 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l41 = l42;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l91 = l41;
            l92 = l40;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l91, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l4, l91, l92, host)?;
                    l93 = 1i32;
                    l94 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                    ops::i32_store8(vm, 0, l95, 1u32, l94)?;
                    s_i32_0 = l95;
                } else {
                    l96 = 0i32;
                    l97 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store8(vm, 0, l98, 0u32, l96)?;
                    ops::i32_store8(vm, 0, l98, 1u32, l97)?;
                    s_i32_0 = l98;
                }
            }
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l99, 1u32)?;
                    l100 = s_i32_0;
                    break 'blk_2;
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l101 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_d59eb513b450(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l25: i32 = 0i32;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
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
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 1114696i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_4;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = 1114707i64;
    l9 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_6;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l4, 0i32, l7, 1i32, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 4u32, l14)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                l27 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                l28 = s_i32_0;
                l29 = 0i32;
                l30 = 0i64;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_5;
                        }
                        l31 = l30;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        'blk_7: {
                            if ops::i64_lt_u(l31, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l32 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l21, l31, host)?;
                                l33 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l34 = s_i32_0;
                                ops::i32_store8(vm, 0, l34, 0u32, l32)?;
                                ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                s_i32_0 = l34;
                            } else {
                                l35 = 0i32;
                                l36 = 0i64;
                                l37 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l38 = s_i32_0;
                                ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                l39 = l38;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l40 = s_i32_0;
                                ops::i32_store8(vm, 0, l40, 0u32, l35)?;
                                ops::i32_store(vm, 0, l40, 4u32, l39)?;
                                s_i32_0 = l40;
                            }
                        }
                        l41 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                l42 = s_i32_0;
                                s_i32_0 = l42;
                            } else {
                                break 'blk_5;
                            }
                        }
                        l43 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l43, l28, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l29 = 1i32;
                                break 'blk_5;
                            } else {
                            }
                        }
                        l30 = ops::i64_add(l30, 1i64);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                'blk_10: {
                    if l29 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l21, l28, host)?;
                l44 = 1114722i64;
                l45 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l46 = s_i32_2;
                ops::i64_store(vm, 0, l46, 0u32, l44)?;
                ops::i64_store(vm, 0, l46, 8u32, l45)?;
                s_i32_4 = ops::i32_load(vm, 0, l26, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_4, host)?;
                l47 = 1114112i64;
                l48 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l49 = s_i32_6;
                ops::i64_store(vm, 0, l49, 0u32, l47)?;
                ops::i64_store(vm, 0, l49, 8u32, l48)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l12, 1i32, l46, 1i32, s_i32_4, 0i32, l49, host)?;
                l50 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l51 = l12;
                        l52 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l53 = s_i32_0;
                        ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                        ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                        l54 = l53;
                        s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                        l55 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l56 = s_i32_0;
                        ops::i32_store(vm, 0, l56, 0u32, l51)?;
                        ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                        ops::i32_store(vm, 0, l56, 8u32, l54)?;
                        ops::i32_store(vm, 0, l56, 12u32, l55)?;
                        l57 = l56;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l57);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_12: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                l58 = s_i32_0;
                l59 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
                'blk_13: {
                    if ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l60 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l58, l59, host)?;
                        l61 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                        ops::i32_store(vm, 0, l62, 4u32, l61)?;
                        s_i32_0 = l62;
                    } else {
                        l63 = 0i32;
                        l64 = 0i64;
                        l65 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l66 = s_i32_0;
                        ops::i64_store(vm, 0, l66, 0u32, l64)?;
                        ops::i64_store(vm, 0, l66, 8u32, l65)?;
                        l67 = l66;
                        l68 = 0i64;
                        l69 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l70 = s_i32_0;
                        ops::i64_store(vm, 0, l70, 0u32, l68)?;
                        ops::i64_store(vm, 0, l70, 8u32, l69)?;
                        l71 = l70;
                        l72 = 0i64;
                        l73 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l74 = s_i32_0;
                        ops::i64_store(vm, 0, l74, 0u32, l72)?;
                        ops::i64_store(vm, 0, l74, 8u32, l73)?;
                        l75 = l74;
                        l76 = 0i64;
                        l77 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l78 = s_i32_0;
                        ops::i64_store(vm, 0, l78, 0u32, l76)?;
                        ops::i64_store(vm, 0, l78, 8u32, l77)?;
                        l79 = l78;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, l67)?;
                        ops::i32_store(vm, 0, l80, 4u32, l71)?;
                        ops::i32_store(vm, 0, l80, 8u32, l75)?;
                        ops::i32_store(vm, 0, l80, 12u32, l79)?;
                        l81 = l80;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l82 = s_i32_0;
                        ops::i32_store8(vm, 0, l82, 0u32, l63)?;
                        ops::i32_store(vm, 0, l82, 4u32, l81)?;
                        s_i32_0 = l82;
                    }
                }
                l83 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                        l84 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l84, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l85 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l85, host)?;
                'blk_15: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l85, host)?;
                l86 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        l87 = l12;
                        l88 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l89 = s_i32_0;
                        ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                        ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                        l90 = l89;
                        s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                        l91 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l92 = s_i32_0;
                        ops::i32_store(vm, 0, l92, 0u32, l87)?;
                        ops::i32_store8(vm, 0, l92, 4u32, l88)?;
                        ops::i32_store(vm, 0, l92, 8u32, l90)?;
                        ops::i32_store(vm, 0, l92, 12u32, l91)?;
                        l93 = l92;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l93);
                    } else {
                    }
                }
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                l94 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                'blk_18: {
                    if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l95 = 1114112i64;
                        l96 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l97 = s_i32_2;
                        ops::i64_store(vm, 0, l97, 0u32, l95)?;
                        ops::i64_store(vm, 0, l97, 8u32, l96)?;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 0i64, l97, host)?;
                        l98 = 1114414i64;
                        l99 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l100 = s_i32_1;
                        ops::i64_store(vm, 0, l100, 0u32, l98)?;
                        ops::i64_store(vm, 0, l100, 8u32, l99)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l100, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_19: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l101 = 1114112i64;
                l102 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l103 = s_i32_2;
                ops::i64_store(vm, 0, l103, 0u32, l101)?;
                ops::i64_store(vm, 0, l103, 8u32, l102)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 1i64, l103, host)?;
                l104 = s_i32_0;
                l105 = 1114112i64;
                l106 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l107 = s_i32_2;
                ops::i64_store(vm, 0, l107, 0u32, l105)?;
                ops::i64_store(vm, 0, l107, 8u32, l106)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l94, 2i64, l107, host)?;
                l108 = s_i32_0;
                l109 = l27;
                l110 = l28;
                l111 = l104;
                l112 = l108;
                l113 = 0i32;
                l114 = 0i32;
                l115 = 0i32;
                l116 = 0i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l117 = s_i32_1;
                ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                l118 = l117;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l119 = s_i32_1;
                ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                l120 = l119;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                l121 = s_i32_1;
                ops::i32_store(vm, 0, l121, 0u32, l109)?;
                ops::i32_store(vm, 0, l121, 4u32, l110)?;
                ops::i32_store(vm, 0, l121, 8u32, l111)?;
                ops::i32_store(vm, 0, l121, 12u32, l112)?;
                ops::i32_store8(vm, 0, l121, 16u32, l113)?;
                ops::i32_store8(vm, 0, l121, 17u32, l114)?;
                ops::i32_store8(vm, 0, l121, 18u32, l115)?;
                ops::i32_store8(vm, 0, l121, 19u32, l116)?;
                ops::i32_store(vm, 0, l121, 20u32, l118)?;
                ops::i32_store(vm, 0, l121, 24u32, l120)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l20, l121, host)?;
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l122 = l12;
    l123 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l20, host)?;
    l124 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i32_store(vm, 0, l127, 0u32, l122)?;
    ops::i32_store8(vm, 0, l127, 4u32, l123)?;
    ops::i32_store(vm, 0, l127, 8u32, l124)?;
    ops::i32_store(vm, 0, l127, 12u32, l126)?;
    l128 = l127;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l128);
    }

    #[inline(never)]
    pub fn f_c263bc7ef5af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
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
    let mut l75: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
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
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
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
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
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
    let mut l264: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l5 = l0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l3, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l13;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l15)?;
            ops::i32_store8(vm, 0, l20, 4u32, l16)?;
            ops::i32_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l27 = s_i32_0;
    l28 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_5: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l32, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, -1i64, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l26, -1i64, host)?;
                l33 = 0i32;
                l34 = 0i64;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_6;
                        }
                        l35 = l34;
                        s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l36 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l27, l35, host)?;
                                l37 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l38 = s_i32_0;
                                ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                                ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                s_i32_0 = l38;
                            } else {
                                l39 = 0i32;
                                l40 = 0i64;
                                l41 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l42 = s_i32_0;
                                ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                l43 = l42;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store8(vm, 0, l44, 0u32, l39)?;
                                ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                s_i32_0 = l44;
                            }
                        }
                        l45 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                l46 = s_i32_0;
                                s_i32_0 = l46;
                            } else {
                                break 'blk_6;
                            }
                        }
                        l47 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l47, l32, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l33 = 1i32;
                                break 'blk_6;
                            } else {
                            }
                        }
                        l34 = ops::i64_add(l34, 1i64);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
                'blk_11: {
                    if ops::i32_eqz(l33) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l32, host)?;
                    } else {
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l48 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_12;
            }
            l49 = l48;
            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
            'blk_14: {
                if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l50 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l24, l49, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                    s_i32_0 = l52;
                } else {
                    l53 = 0i32;
                    l54 = 0i64;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l53)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    s_i32_0 = l58;
                }
            }
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = l60;
                } else {
                    break 'blk_12;
                }
            }
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
            l62 = s_i32_0;
            l63 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l65 = s_i32_0;
            l66 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l66, l65) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                    l67 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l61, host)?;
                        'blk_19: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l62, l67, host)?;
                            } else {
                            }
                        }
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
            'blk_20: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l62, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l69 = s_i32_0;
                    l70 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
                    l71 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                    l72 = s_i32_0;
                    l73 = 0i32;
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l73, l72) != 0 {
                                break 'blk_21;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l71, ops::i32_mul(l73, 4i32)), 0u32)?;
                            l74 = s_i32_0;
                            'blk_23: {
                                s_i32_1 = ops::i32_load(vm, 0, l74, 4u32)?;
                                l75 = 1114392i64;
                                l76 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l77 = s_i32_2;
                                ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l13, s_i32_1, l77, 1i32, host)?;
                                l78 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
                                'blk_24: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l79 = l13;
                                        l80 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l81 = s_i32_0;
                                        ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                        ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                        l82 = l81;
                                        s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l84 = s_i32_0;
                                        ops::i32_store(vm, 0, l84, 0u32, l79)?;
                                        ops::i32_store8(vm, 0, l84, 4u32, l80)?;
                                        ops::i32_store(vm, 0, l84, 8u32, l82)?;
                                        ops::i32_store(vm, 0, l84, 12u32, l83)?;
                                        l85 = l84;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l85);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l78, 5u32)?;
                                l86 = s_i32_0;
                                'blk_25: {
                                    if ops::i32_eqz(l86) != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l74, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l13, s_i32_1, host)?;
                                        l87 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
                                        'blk_26: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l88 = l13;
                                                l89 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l90 = s_i32_0;
                                                ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                                ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                                l91 = l90;
                                                s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                                                l92 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l93 = s_i32_0;
                                                ops::i32_store(vm, 0, l93, 0u32, l88)?;
                                                ops::i32_store8(vm, 0, l93, 4u32, l89)?;
                                                ops::i32_store(vm, 0, l93, 8u32, l91)?;
                                                ops::i32_store(vm, 0, l93, 12u32, l92)?;
                                                l94 = l93;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l94);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l87, 5u32)?;
                                        l86 = s_i32_0;
                                    } else {
                                    }
                                }
                                'blk_27: {
                                    if l86 != 0 {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l69, l74, host)?;
                                    } else {
                                    }
                                }
                            }
                            l73 = ops::i32_add(l73, 1i32);
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l69, host)?;
                    l95 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l96 = s_i32_0;
                            l97 = l95;
                            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                            l98 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                            l99 = s_i32_0;
                            l100 = 0i32;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l100, l99) != 0 {
                                        break 'blk_29;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l98, ops::i32_mul(l100, 4i32)), 0u32)?;
                                    l101 = s_i32_0;
                                    'blk_31: {
                                        s_i32_1 = ops::i32_load(vm, 0, l101, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l13, s_i32_1, host)?;
                                        l102 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
                                        l13 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
                                        'blk_32: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l103 = l13;
                                                l104 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l105 = s_i32_0;
                                                ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                                ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                                l106 = l105;
                                                s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
                                                l107 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l108 = s_i32_0;
                                                ops::i32_store(vm, 0, l108, 0u32, l103)?;
                                                ops::i32_store8(vm, 0, l108, 4u32, l104)?;
                                                ops::i32_store(vm, 0, l108, 8u32, l106)?;
                                                ops::i32_store(vm, 0, l108, 12u32, l107)?;
                                                l109 = l108;
                                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                return Ok(l109);
                                            } else {
                                            }
                                        }
                                        l110 = l101;
                                        s_i32_1 = ops::i32_load8_u(vm, 0, l102, 5u32)?;
                                        l111 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                        l112 = s_i32_1;
                                        vm.memory_copy(0, 0, l112, l110, 28i32, host)?;
                                        ops::i32_store8(vm, 0, l112, 16u32, l111)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l96, l112, host)?;
                                    }
                                    l100 = ops::i32_add(l100, 1i32);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l96, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                            l95 = s_i32_0;
                        } else {
                        }
                    }
                    l113 = l95;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 4u32)?;
                    l115 = s_i32_0;
                    l116 = 0i32;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l116, l115) != 0 {
                                break 'blk_33;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l114, ops::i32_mul(l116, 4i32)), 0u32)?;
                            l117 = s_i32_0;
                            'blk_35: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l13, l117, host)?;
                                l118 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                'blk_36: {
                                    if s_i32_0 != 0 {
                                        l119 = l13;
                                        l120 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l121 = s_i32_0;
                                        ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                                        ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                                        l122 = l121;
                                        s_i32_0 = ops::i32_load(vm, 0, l118, 12u32)?;
                                        l123 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l124 = s_i32_0;
                                        ops::i32_store(vm, 0, l124, 0u32, l119)?;
                                        ops::i32_store8(vm, 0, l124, 4u32, l120)?;
                                        ops::i32_store(vm, 0, l124, 8u32, l122)?;
                                        ops::i32_store(vm, 0, l124, 12u32, l123)?;
                                        l125 = l124;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l125);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 0i32, host)?;
                                'blk_37: {
                                    if s_i32_0 != 0 {
                                        break 'blk_35;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l118, 8u32)?;
                                l126 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                l127 = ops::i64_extend_i32_u(s_i32_0);
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, l126, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l126, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                l128 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l22, l128, host)?;
                                'blk_38: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                        l129 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l129, l126, host)?;
                                        l130 = l48;
                                        'blk_39: {
                                            'blk_40: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(1i32) != 0 {
                                                    break 'blk_39;
                                                }
                                                l131 = l130;
                                                s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                'blk_41: {
                                                    if ops::i64_lt_u(l131, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l132 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l26, l131, host)?;
                                                        l133 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l134 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                                        ops::i64_store(vm, 0, l134, 8u32, l133)?;
                                                        s_i32_0 = l134;
                                                    } else {
                                                        l135 = 0i32;
                                                        l136 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l137 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l137, 0u32, l135)?;
                                                        ops::i64_store(vm, 0, l137, 8u32, l136)?;
                                                        s_i32_0 = l137;
                                                    }
                                                }
                                                l138 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                                'blk_42: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l138, 8u32)?;
                                                        l139 = s_i64_0;
                                                        s_i64_0 = l139;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l140 = s_i64_0;
                                                'blk_43: {
                                                    if ops::i64_eq(l140, -1i64) != 0 {
                                                        break 'blk_39;
                                                    } else {
                                                    }
                                                }
                                                l141 = l140;
                                                s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                                'blk_44: {
                                                    if ops::i64_lt_u(l141, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l142 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l23, l141, host)?;
                                                        l143 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l144 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l144, 0u32, l142)?;
                                                        ops::i32_store(vm, 0, l144, 4u32, l143)?;
                                                        s_i32_0 = l144;
                                                    } else {
                                                        l145 = 0i32;
                                                        l146 = 0i64;
                                                        l147 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l148 = s_i32_0;
                                                        ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                                        ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                                        l149 = l148;
                                                        l150 = 0i64;
                                                        l151 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l152 = s_i32_0;
                                                        ops::i64_store(vm, 0, l152, 0u32, l150)?;
                                                        ops::i64_store(vm, 0, l152, 8u32, l151)?;
                                                        l153 = l152;
                                                        l154 = 0i64;
                                                        l155 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l156 = s_i32_0;
                                                        ops::i64_store(vm, 0, l156, 0u32, l154)?;
                                                        ops::i64_store(vm, 0, l156, 8u32, l155)?;
                                                        l157 = l156;
                                                        l158 = 0i64;
                                                        l159 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l160 = s_i32_0;
                                                        ops::i64_store(vm, 0, l160, 0u32, l158)?;
                                                        ops::i64_store(vm, 0, l160, 8u32, l159)?;
                                                        l161 = l160;
                                                        l162 = 0i32;
                                                        l163 = 0i32;
                                                        l164 = 0i32;
                                                        l165 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l166 = s_i32_0;
                                                        ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                                                        ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                                                        l167 = l166;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l168 = s_i32_0;
                                                        ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                                                        ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                                                        l169 = l168;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l170 = s_i32_0;
                                                        ops::i32_store(vm, 0, l170, 0u32, l149)?;
                                                        ops::i32_store(vm, 0, l170, 4u32, l153)?;
                                                        ops::i32_store(vm, 0, l170, 8u32, l157)?;
                                                        ops::i32_store(vm, 0, l170, 12u32, l161)?;
                                                        ops::i32_store8(vm, 0, l170, 16u32, l162)?;
                                                        ops::i32_store8(vm, 0, l170, 17u32, l163)?;
                                                        ops::i32_store8(vm, 0, l170, 18u32, l164)?;
                                                        ops::i32_store8(vm, 0, l170, 19u32, l165)?;
                                                        ops::i32_store(vm, 0, l170, 20u32, l167)?;
                                                        ops::i32_store(vm, 0, l170, 24u32, l169)?;
                                                        l171 = l170;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l172 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l172, 0u32, l145)?;
                                                        ops::i32_store(vm, 0, l172, 4u32, l171)?;
                                                        s_i32_0 = l172;
                                                    }
                                                }
                                                l173 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l173, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                                                        l174 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l129, l174, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l175 = l130;
                                                s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                'blk_46: {
                                                    if ops::i64_lt_u(l175, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l176 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l25, l175, host)?;
                                                        l177 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l178 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l178, 0u32, l176)?;
                                                        ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                                        s_i32_0 = l178;
                                                    } else {
                                                        l179 = 0i32;
                                                        l180 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l181 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l181, 0u32, l179)?;
                                                        ops::i64_store(vm, 0, l181, 8u32, l180)?;
                                                        s_i32_0 = l181;
                                                    }
                                                }
                                                l182 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l182, 8u32)?;
                                                        l183 = s_i64_0;
                                                        s_i64_0 = l183;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l130 = s_i64_0;
                                                continue 'blk_40;
                                                break 'blk_40;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l129, host)?;
                                        l184 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l184, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l185 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l184, 4u32)?;
                                        l186 = ops::i64_extend_i32_u(s_i32_0);
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(ops::i64_gt_u(l186, 0i64)) != 0 {
                                                    break 'blk_48;
                                                }
                                                l186 = ops::i64_sub(l186, 1i64);
                                                l187 = l184;
                                                l188 = l186;
                                                s_i32_1 = ops::i32_load(vm, 0, l187, 4u32)?;
                                                'blk_50: {
                                                    if ops::i64_lt_u(l188, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l189 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l187, l188, host)?;
                                                        l190 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l191 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l191, 0u32, l189)?;
                                                        ops::i32_store(vm, 0, l191, 4u32, l190)?;
                                                        s_i32_0 = l191;
                                                    } else {
                                                        l192 = 0i32;
                                                        l193 = 0i64;
                                                        l194 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l195 = s_i32_0;
                                                        ops::i64_store(vm, 0, l195, 0u32, l193)?;
                                                        ops::i64_store(vm, 0, l195, 8u32, l194)?;
                                                        l196 = l195;
                                                        l197 = 0i64;
                                                        l198 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l199 = s_i32_0;
                                                        ops::i64_store(vm, 0, l199, 0u32, l197)?;
                                                        ops::i64_store(vm, 0, l199, 8u32, l198)?;
                                                        l200 = l199;
                                                        l201 = 0i64;
                                                        l202 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l203 = s_i32_0;
                                                        ops::i64_store(vm, 0, l203, 0u32, l201)?;
                                                        ops::i64_store(vm, 0, l203, 8u32, l202)?;
                                                        l204 = l203;
                                                        l205 = 0i64;
                                                        l206 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l207 = s_i32_0;
                                                        ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                        ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                        l208 = l207;
                                                        l209 = 0i32;
                                                        l210 = 0i32;
                                                        l211 = 0i32;
                                                        l212 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l213 = s_i32_0;
                                                        ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                                                        ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                                                        l214 = l213;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l215 = s_i32_0;
                                                        ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
                                                        ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
                                                        l216 = l215;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l217 = s_i32_0;
                                                        ops::i32_store(vm, 0, l217, 0u32, l196)?;
                                                        ops::i32_store(vm, 0, l217, 4u32, l200)?;
                                                        ops::i32_store(vm, 0, l217, 8u32, l204)?;
                                                        ops::i32_store(vm, 0, l217, 12u32, l208)?;
                                                        ops::i32_store8(vm, 0, l217, 16u32, l209)?;
                                                        ops::i32_store8(vm, 0, l217, 17u32, l210)?;
                                                        ops::i32_store8(vm, 0, l217, 18u32, l211)?;
                                                        ops::i32_store8(vm, 0, l217, 19u32, l212)?;
                                                        ops::i32_store(vm, 0, l217, 20u32, l214)?;
                                                        ops::i32_store(vm, 0, l217, 24u32, l216)?;
                                                        l218 = l217;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l219 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l219, 0u32, l192)?;
                                                        ops::i32_store(vm, 0, l219, 4u32, l218)?;
                                                        s_i32_0 = l219;
                                                    }
                                                }
                                                l220 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l220, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l220, 4u32)?;
                                                        l221 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l185, l221, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l222 = l13;
                                        l223 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l185, host)?;
                                        l224 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l225 = s_i32_0;
                                        ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                                        ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                                        l226 = l225;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l227 = s_i32_0;
                                        ops::i32_store(vm, 0, l227, 0u32, l222)?;
                                        ops::i32_store8(vm, 0, l227, 4u32, l223)?;
                                        ops::i32_store(vm, 0, l227, 8u32, l224)?;
                                        ops::i32_store(vm, 0, l227, 12u32, l226)?;
                                        l228 = l227;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l228);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l126, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, s_i32_1, host)?;
                                l229 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l229, 0u32)?;
                                l13 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l229, 4u32)?;
                                'blk_52: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l230 = l13;
                                        l231 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l232 = s_i32_0;
                                        ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                                        ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                                        l233 = l232;
                                        s_i32_0 = ops::i32_load(vm, 0, l229, 12u32)?;
                                        l234 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l235 = s_i32_0;
                                        ops::i32_store(vm, 0, l235, 0u32, l230)?;
                                        ops::i32_store8(vm, 0, l235, 4u32, l231)?;
                                        ops::i32_store(vm, 0, l235, 8u32, l233)?;
                                        ops::i32_store(vm, 0, l235, 12u32, l234)?;
                                        l236 = l235;
                                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                                        return Ok(l236);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l229, 8u32)?;
                                l237 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l237, 0u32)?;
                                l238 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l237, 4u32)?;
                                l239 = s_i32_0;
                                l240 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l240, l239) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l238, ops::i32_mul(l240, 4i32)), 0u32)?;
                                        l241 = s_i32_0;
                                        'blk_55: {
                                            l242 = 0i32;
                                            l243 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l243, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l244 = l243;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    'blk_58: {
                                                        if ops::i64_lt_u(l244, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l245 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l27, l244, host)?;
                                                            l246 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l247 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l247, 0u32, l245)?;
                                                            ops::i32_store(vm, 0, l247, 4u32, l246)?;
                                                            s_i32_0 = l247;
                                                        } else {
                                                            l248 = 0i32;
                                                            l249 = 0i64;
                                                            l250 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l251 = s_i32_0;
                                                            ops::i64_store(vm, 0, l251, 0u32, l249)?;
                                                            ops::i64_store(vm, 0, l251, 8u32, l250)?;
                                                            l252 = l251;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l253 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l253, 0u32, l248)?;
                                                            ops::i32_store(vm, 0, l253, 4u32, l252)?;
                                                            s_i32_0 = l253;
                                                        }
                                                    }
                                                    l254 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l254, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l254, 4u32)?;
                                                            l255 = s_i32_0;
                                                            s_i32_0 = l255;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l256 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l256, l241, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l242 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l243 = ops::i64_add(l243, 1i64);
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_eqz(l242) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l241, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l241, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, l48, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l26, l127, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l240 = ops::i32_add(l240, 1i32);
                                        continue 'blk_54;
                                        break 'blk_54;
                                    }
                                }
                            }
                            l116 = ops::i32_add(l116, 1i32);
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                } else {
                }
            }
            l48 = ops::i64_add(l48, 1i64);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l257 = l13;
    l258 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l259 = s_i32_0;
    ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
    ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
    l260 = l259;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l261 = s_i32_0;
    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
    l262 = l261;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i32_store(vm, 0, l263, 0u32, l257)?;
    ops::i32_store8(vm, 0, l263, 4u32, l258)?;
    ops::i32_store(vm, 0, l263, 8u32, l260)?;
    ops::i32_store(vm, 0, l263, 12u32, l262)?;
    l264 = l263;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l264);
    }

    #[inline(never)]
    pub fn f_c27891288671(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 17u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l11;
            l13 = 2i32;
            l14 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = l1;
            l19 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l20 = s_i32_0;
            vm.memory_copy(0, 0, l20, l18, 28i32, host)?;
            ops::i32_store8(vm, 0, l20, 17u32, l19)?;
            l21 = l20;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l23 = s_i32_0;
            vm.memory_copy(0, 0, l23, l21, 28i32, host)?;
            ops::i32_store8(vm, 0, l23, 18u32, l22)?;
            l24 = l23;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 5u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l26 = s_i32_0;
            vm.memory_copy(0, 0, l26, l24, 28i32, host)?;
            ops::i32_store8(vm, 0, l26, 19u32, l25)?;
            l27 = l26;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l29 = s_i32_0;
            vm.memory_copy(0, 0, l29, l27, 28i32, host)?;
            ops::i32_store(vm, 0, l29, 20u32, l28)?;
            l30 = l29;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l32 = s_i32_0;
            vm.memory_copy(0, 0, l32, l30, 28i32, host)?;
            ops::i32_store(vm, 0, l32, 24u32, l31)?;
            l33 = l32;
            l34 = l11;
            l35 = 1i32;
            l36 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l34)?;
            ops::i32_store8(vm, 0, l39, 4u32, l35)?;
            ops::i32_store(vm, 0, l39, 8u32, l36)?;
            ops::i32_store(vm, 0, l39, 12u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l40);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l11, s_i32_1, 1i32, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l42 = l11;
            l43 = 2i32;
            l44 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l42)?;
            ops::i32_store8(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l48 = l1;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l50 = s_i32_0;
            vm.memory_copy(0, 0, l50, l48, 28i32, host)?;
            ops::i32_store8(vm, 0, l50, 17u32, l49)?;
            l51 = l50;
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l53 = s_i32_0;
            vm.memory_copy(0, 0, l53, l51, 28i32, host)?;
            ops::i32_store8(vm, 0, l53, 18u32, l52)?;
            l54 = l53;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l56 = s_i32_0;
            vm.memory_copy(0, 0, l56, l54, 28i32, host)?;
            ops::i32_store(vm, 0, l56, 20u32, l55)?;
            l57 = l56;
            l58 = l11;
            l59 = 1i32;
            l60 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            l62 = l61;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l58)?;
            ops::i32_store8(vm, 0, l63, 4u32, l59)?;
            ops::i32_store(vm, 0, l63, 8u32, l60)?;
            ops::i32_store(vm, 0, l63, 12u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l64);
        } else {
        }
    }
    l65 = l11;
    l66 = 0i32;
    l67 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l65)?;
    ops::i32_store8(vm, 0, l70, 4u32, l66)?;
    ops::i32_store(vm, 0, l70, 8u32, l67)?;
    ops::i32_store(vm, 0, l70, 12u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l71);
    }

}
