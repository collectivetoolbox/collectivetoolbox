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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_5`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_6d34749ed464_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l2: i64 = 0i64;
        let mut l3: i32 = 0i32;
        let mut l4: i64 = 0i64;
        let mut l5: i64 = 0i64;
        let mut l6: i32 = 0i32;
        let mut l7: i64 = 0i64;
        let mut l8: i32 = 0i32;
        let mut l9: i64 = 0i64;
        let mut l10: i32 = 0i32;
        let mut l11: i64 = 0i64;
        let mut l12: i64 = 0i64;
        let mut l13: i64 = 0i64;
        let mut l14: i32 = 0i32;
        let mut l15: i64 = 0i64;
        let mut l16: i64 = 0i64;
        let mut l17: i64 = 0i64;
        let mut l18: i64 = 0i64;
        let mut l19: i32 = 0i32;
        let mut l20: i64 = 0i64;
        let mut l21: i64 = 0i64;
        let mut l22: i64 = 0i64;
        let mut l23: i64 = 0i64;
        let mut l24: i32 = 0i32;
        let mut l25: i64 = 0i64;
        let mut l26: i64 = 0i64;
        let mut l27: i32 = 0i32;
        let mut l28: i32 = 0i32;
        let mut l29: i64 = 0i64;
        let mut l30: i32 = 0i32;
        let mut l31: i32 = 0i32;
        let mut l32: i64 = 0i64;
        let mut l33: i32 = 0i32;
        let mut l34: i32 = 0i32;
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
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i64 = 0i64;
        let mut l50: i32 = 0i32;
        let mut l51: i32 = 0i32;
        let mut l52: i64 = 0i64;
        let mut l53: i64 = 0i64;
        let mut l54: i64 = 0i64;
        let mut l55: i32 = 0i32;
        let mut l56: i64 = 0i64;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
        l2 = s_i64_0;
        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
        'blk_1: {
            if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
        l3 = s_i32_0;
        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
        l4 = s_i64_0;
        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_2: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                'blk_3: {
                    if ops::i32_eq(l3, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_4: {
                            if ops::i32_eq(l3, s_i32_1) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                'blk_5: {
                                    if ops::i32_eq(l3, s_i32_1) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                        'blk_6: {
                                            if ops::i32_eq(l3, s_i32_1) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                s_i32_0 = ops::i32_eq(l3, s_i32_1);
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
        'blk_7: {
            if s_i32_0 != 0 {
                l5 = l4;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l5));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_8: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_9: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
                l7 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l7));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_10: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                l9 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l9));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_12: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l10 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                l11 = s_i64_0;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_13;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
                        l11 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_15: {
                            if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_16: {
                            if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, 1i64, host)?;
                                l12 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l12));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l11, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l11 = s_i64_0;
                            }
                        }
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
                l13 = l11;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l13));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_17: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                l14 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 0u32)?;
                l15 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                l16 = s_i64_0;
                l17 = 0i64;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        'blk_20: {
                            if ops::i64_lt_u(l17, l15) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l16, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_18;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l16, host)?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l17, 1i64, host)?;
                        l17 = s_i64_0;
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                l18 = 0i64;
                'blk_21: {
                    'blk_22: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l18, l15)) != 0 {
                            break 'blk_21;
                        }
                        'blk_23: {
                            if ops::i64_gt_u(l18, 0i64) != 0 {
                                s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                                s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l0, l16, s_i32_2, host)?;
                                l16 = s_i64_0;
                            } else {
                            }
                        }
                        vm.enter_call()?;
                        let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l16, host);
                        vm.exit_call();
                        s_i64_0 = __call_res?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l18, 1i64, host)?;
                        l18 = s_i64_0;
                        continue 'blk_22;
                        break 'blk_22;
                    }
                }
                s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
                let __t0 = l0;
                let __t1 = l16;
                let __t2 = s_i32_2;
                return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 11usize, __t0, __t1, __t2);
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_24: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                l19 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                l20 = s_i64_0;
                'blk_25: {
                    'blk_26: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_25;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l20, host)?;
                        l20 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_27: {
                            if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_28: {
                            if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l20, 1i64, host)?;
                                l21 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l21));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l20, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l20 = s_i64_0;
                            }
                        }
                        continue 'blk_26;
                        break 'blk_26;
                    }
                }
                l22 = l20;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l22));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_29: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l23 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l23, host)?;
                l24 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                l25 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l25));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_30: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l26 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l26, host)?;
                l27 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                let __t3 = l0;
                let __t4 = s_i64_1;
                l0 = __t3;
                l1 = __t4;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_31: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l28 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                let __t5 = l0;
                let __t6 = s_i64_1;
                l0 = __t5;
                l1 = __t6;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_32: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l29 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_33: {
                    if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l29, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_34: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, 1i64, host)?;
                        l29 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l29, host)?;
                        l30 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                        l29 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l29, host)?;
                l31 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                l32 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l32));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_35: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l33 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l34 = s_i32_0;
                vm.deduct_1(host)?;
                s_i64_1 = ops::i64_load(vm, 0, l34, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                l35 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_36: {
                    if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_37: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                        l36 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l36));
                    } else {
                        let __t7 = l0;
                        let __t8 = l35;
                        l0 = __t7;
                        l1 = __t8;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_38: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l4, host)?;
                l37 = s_i32_0;
                vm.deduct_1(host)?;
                s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                l38 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l39 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
                let __t9 = l0;
                let __t10 = s_i64_1;
                l0 = __t9;
                l1 = __t10;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_39: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                vm.deduct_1(host)?;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l40 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_40: {
                    if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                        l40 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l40, host)?;
                        l41 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                        l40 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l40, host)?;
                l42 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                let __t11 = l0;
                let __t12 = s_i64_1;
                l0 = __t11;
                l1 = __t12;
                continue 'self_tail;
            } else {
            }
        }
        vm.deduct_1(host)?;
        s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_42: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                let __t13 = l0;
                let __t14 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 15usize, __t13, __t14);
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_43: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                let __t15 = l0;
                let __t16 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 16usize, __t15, __t16);
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_44: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l43 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_45: {
                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l43, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l43, host)?;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                        s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    }
                }
                l44 = s_i64_0;
                'blk_47: {
                    'blk_48: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_47;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_49: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_50: {
                            if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l45 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l45));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_48;
                        break 'blk_48;
                    }
                }
                l46 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 27usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_51: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                l47 = l4;
                'blk_52: {
                    'blk_53: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_52;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l47, host)?;
                        l47 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_54: {
                            if ops::i64_ge_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 28usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_55: {
                            if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, 1i64, host)?;
                                l48 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l48));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l47, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l47 = s_i64_0;
                            }
                        }
                        continue 'blk_53;
                        break 'blk_53;
                    }
                }
                l49 = l47;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 29usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_56: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t17 = l0;
                let __t18 = s_i64_1;
                l0 = __t17;
                l1 = __t18;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 30usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_57: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t19 = l0;
                let __t20 = s_i64_1;
                l0 = __t19;
                l1 = __t20;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 31usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_58: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l50 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l51 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l51, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t21 = l0;
                let __t22 = s_i64_1;
                l0 = __t21;
                l1 = __t22;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 32usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_59: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l52 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_60: {
                    if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l52, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l52, 1i64, host)?;
                        l53 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l53));
                    } else {
                        let __t23 = l0;
                        let __t24 = l52;
                        l0 = __t23;
                        l1 = __t24;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 33usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_62: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_1 = vm.get_mapped_i32(g_map, 34usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                s_i32_0 = ops::i32_eq(l3, s_i32_1);
            }
        }
        'blk_63: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l54 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l54, host)?;
                l55 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l55, 8u32)?;
                l56 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l56));
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 35usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_64: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_1 = vm.get_mapped_i32(g_map, 36usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                'blk_65: {
                    if ops::i32_eq(l3, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 37usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_66: {
                            if ops::i32_ge_u(l3, s_i32_1) != 0 {
                                s_i32_1 = vm.get_mapped_i32(g_map, 38usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                s_i32_0 = ops::i32_le_u(l3, s_i32_1);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 39usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                'blk_68: {
                                    if ops::i32_eq(l3, s_i32_1) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 40usize)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                        s_i32_0 = ops::i32_eq(l3, s_i32_1);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_69: {
            if s_i32_0 != 0 {
                let __t25 = l0;
                let __t26 = l4;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 41usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        'blk_70: {
            if ops::i32_ge_u(l3, s_i32_1) != 0 {
                s_i32_1 = vm.get_mapped_i32(g_map, 42usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                s_i32_0 = ops::i32_le_u(l3, s_i32_1);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_71: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_1 = vm.get_mapped_i32(g_map, 43usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                'blk_72: {
                    if ops::i32_ge_u(l3, s_i32_1) != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 44usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        s_i32_0 = ops::i32_le_u(l3, s_i32_1);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_73: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 45usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                        'blk_74: {
                            if ops::i32_ge_u(l3, s_i32_1) != 0 {
                                s_i32_1 = vm.get_mapped_i32(g_map, 46usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                s_i32_0 = ops::i32_le_u(l3, s_i32_1);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 47usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                'blk_76: {
                                    if ops::i32_ge_u(l3, s_i32_1) != 0 {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 48usize)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                        s_i32_0 = ops::i32_le_u(l3, s_i32_1);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_77: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_1 = vm.get_mapped_i32(g_map, 49usize)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                        'blk_78: {
                                            if ops::i32_eq(l3, s_i32_1) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_1 = vm.get_mapped_i32(g_map, 50usize)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                'blk_79: {
                                                    if ops::i32_eq(l3, s_i32_1) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        s_i32_1 = vm.get_mapped_i32(g_map, 51usize)?;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                        'blk_80: {
                                                            if ops::i32_ge_u(l3, s_i32_1) != 0 {
                                                                s_i32_1 = vm.get_mapped_i32(g_map, 52usize)?;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                s_i32_0 = ops::i32_le_u(l3, s_i32_1);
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
        'blk_81: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t27 = l0;
                let __t28 = s_i64_1;
                l0 = __t27;
                l1 = __t28;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_1 = vm.get_mapped_i32(g_map, 53usize)?;
        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
        vm.deduct_1(host)?;
        'blk_82: {
            if ops::i32_eq(l3, s_i32_1) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_1 = vm.get_mapped_i32(g_map, 54usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                s_i32_0 = ops::i32_eq(l3, s_i32_1);
            }
        }
        'blk_83: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_6d34749ed464(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t29 = l0;
                let __t30 = s_i64_1;
                l0 = __t29;
                l1 = __t30;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_6d34749ed464(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_6d34749ed464_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_690947627175(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l2 = s_i64_0;
    l3 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 2i64, host)?;
                    l2 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                    l3 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l5 = l2;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_c7ae1491cdea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l3 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    l4 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l6 = l7;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
            l2 = s_i64_0;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_2, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 8usize, l0, l2, s_i32_2, host)?;
            l2 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l10)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
                    l13 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                    l2 = s_i64_0;
                    l14 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l14)) != 0 {
                                break 'blk_7;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_9: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    l14 = 1i32;
                                } else {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_2, host)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 8usize, l0, l2, s_i32_2, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l2, host)?;
                                    l15 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l15, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                    l16 = l17;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
                                            l18 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                                            l16 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                                            l2 = s_i64_0;
                                        }
                                    }
                                    l19 = l12;
                                    l20 = l13;
                                    s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                                    l21 = s_i32_1;
                                    l22 = l16;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l23 = s_i32_1;
                                    ops::i32_store(vm, 0, l23, 0u32, l19)?;
                                    ops::i32_store(vm, 0, l23, 4u32, l20)?;
                                    ops::i32_store(vm, 0, l23, 8u32, l21)?;
                                    ops::i32_store(vm, 0, l23, 12u32, l22)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l23, host)?;
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                } else {
                    l10 = 1i32;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l24 = l3;
    l25 = l4;
    l26 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l9, host)?;
    l27 = s_i32_0;
    l28 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
    ops::i32_store(vm, 0, l29, 4u32, l25)?;
    ops::i32_store(vm, 0, l29, 8u32, l26)?;
    ops::i32_store(vm, 0, l29, 12u32, l27)?;
    ops::i64_store(vm, 0, l29, 16u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_1a2363c9fb24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
            l9 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l9, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l8 = 1i32;
                } else {
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_ret_i64(vm, c_map, 8usize, l0, l4, l9, l5, l6, l7, host)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = 0i32;
    l11 = l1;
    l12 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l6, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l7, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 64i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l10)?;
    ops::i64_store(vm, 0, l26, 8u32, l11)?;
    ops::i64_store(vm, 0, l26, 16u32, l12)?;
    ops::i32_store8(vm, 0, l26, 24u32, l13)?;
    ops::i32_store(vm, 0, l26, 28u32, l14)?;
    ops::i32_store(vm, 0, l26, 32u32, l15)?;
    ops::i32_store(vm, 0, l26, 36u32, l16)?;
    ops::i32_store(vm, 0, l26, 40u32, l17)?;
    ops::i32_store(vm, 0, l26, 44u32, l19)?;
    ops::i32_store(vm, 0, l26, 48u32, l21)?;
    ops::i32_store(vm, 0, l26, 52u32, l23)?;
    ops::i32_store(vm, 0, l26, 56u32, l24)?;
    ops::i32_store(vm, 0, l26, 60u32, l25)?;
    l27 = l26;
    l28 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_b110a9a42023(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l10)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l11, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l10 = 1i32;
                } else {
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64(vm, c_map, 8usize, l0, l4, l11, l5, l6, l7, l8, l9, host)?;
                    l4 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 1i32;
    l13 = l1;
    l14 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l6, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l7, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l8, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 64i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l12)?;
    ops::i64_store(vm, 0, l26, 8u32, l13)?;
    ops::i64_store(vm, 0, l26, 16u32, l14)?;
    ops::i32_store8(vm, 0, l26, 24u32, l15)?;
    ops::i32_store(vm, 0, l26, 28u32, l16)?;
    ops::i32_store(vm, 0, l26, 32u32, l17)?;
    ops::i32_store(vm, 0, l26, 36u32, l18)?;
    ops::i32_store(vm, 0, l26, 40u32, l20)?;
    ops::i32_store(vm, 0, l26, 44u32, l21)?;
    ops::i32_store(vm, 0, l26, 48u32, l22)?;
    ops::i32_store(vm, 0, l26, 52u32, l23)?;
    ops::i32_store(vm, 0, l26, 56u32, l24)?;
    ops::i32_store(vm, 0, l26, 60u32, l25)?;
    l27 = l26;
    l28 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_24b8b2f62cc7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 4i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 5i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 6i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 7i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 1i32, 8589980642i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 2i32, 8589980643i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 10i32, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 11i32, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 4i32, 8589982083i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 12i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 13i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 14i32, host)?;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 15i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 17i32, host)?;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
            s_i32_0 = l0;
            'blk_19: {
                if s_i32_1 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_24b8b2f62cc7(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 18i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l10 = s_i32_0;
            l11 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    'blk_23: {
                        if ops::i64_gt_u(l11, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_24b8b2f62cc7(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    l11 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 19i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_24b8b2f62cc7(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 20i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, 0i64, host)?;
            l12 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 0i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_24b8b2f62cc7(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l12, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l9, 21i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l9, 24i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_6 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, 21i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 10usize, l0, l1, l2, l4, l6, l7, s_i32_6, s_i32_7, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_4bf39cbfb177(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 3i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 4i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 5i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 6i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 7i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 12i32, host)?;
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 2i32;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 8i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980642i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 9i32, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980643i64;
                        } else {
                            s_i64_0 = 8589980641i64;
                        }
                    }
                }
            }
            l11 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, l10, l11, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 10i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 11i32, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, 4i32, 8589982083i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, 3i32, 8589982082i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 13i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 14i32, host)?;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, l5, l3, l4, 0i32, 8589980641i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 15i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 16i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_8, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 18i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l12 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l13 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    'blk_23: {
                        if ops::i64_gt_u(l13, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l12, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l13, 1i64, host)?;
                    l13 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 19i32, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_8, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 20i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, 0i64, host)?;
            l14 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
                } else {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l14, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 21i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 0i32, s_i32_7, host)?;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l19 = s_i32_0;
            l20 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l20, l19) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                    l21 = s_i32_0;
                    'blk_31: {
                        vm.enter_call()?;
                        let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l21, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l20 = ops::i32_add(l20, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 22i32, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l22 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 1i32, s_i32_7, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l22, 16u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l25 = s_i32_0;
            l26 = 0i32;
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l26, l25) != 0 {
                        break 'blk_33;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l24, ops::i32_mul(l26, 4i32)), 0u32)?;
                    l27 = s_i32_0;
                    'blk_35: {
                        s_i32_8 = ops::i32_load(vm, 0, l27, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l26 = ops::i32_add(l26, 1i32);
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 23i32, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l28 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 2i32, s_i32_7, host)?;
            s_i32_8 = ops::i32_load(vm, 0, l28, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, s_i32_8, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, 24i32, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l29 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l8, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l6, l7, 3i32, s_i32_7, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, s_i32_1, 0i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l29, 20u32)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            l32 = s_i32_0;
            l33 = 0i32;
            'blk_38: {
                'blk_39: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l33, l32) != 0 {
                        break 'blk_38;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                    l34 = s_i32_0;
                    'blk_40: {
                        vm.enter_call()?;
                        let __call_res = Self::f_4bf39cbfb177(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l34, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l33 = ops::i32_add(l33, 1i32);
                    continue 'blk_39;
                    break 'blk_39;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_a8988770418f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t0 = 3i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t1 = 4i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t2 = 5i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t3 = 6i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t4 = 7i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t5 = 8i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t6 = 9i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            let __t7 = 10i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t7);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_a8988770418f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a8988770418f_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_eec660400f87_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 3i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 4i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 5i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            let __t2 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 6i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            let __t3 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 7i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            let __t4 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_eec660400f87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_eec660400f87_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_86d207ef06e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 4i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 2147483648i64, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, 1i32, s_i32_3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 6i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, i64::MIN, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_1, 1i32, s_i32_3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_bfb6095be8ee_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_bfb6095be8ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_bfb6095be8ee_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6975320b83d4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 0i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, s_i32_1, ops::i64_extend_i32_u(ops::i32_and(l2, 255i32)), host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6975320b83d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_6975320b83d4_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_334fe18e20b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = ops::i32_and(l4, 65535i32);
    l7 = ops::i32_ne(ops::i32_and(l4, 65536i32), 0i32);
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l5, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l3, l1, l2, 3i32, 8589982082i64, host)?;
            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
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
                        s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, ops::i64_extend_i32_u(l13), host)?;
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l15 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 0u32)?;
    l16 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l17 = s_i64_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_7: {
                if l7 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l3, l1, l2, 2i32, 8589980643i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l16, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l17, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_9: {
                if l7 != 0 {
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, 0i64, i64::MIN, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l15, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, -1i64, 9223372036854775807i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l15, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            l18 = l16;
            l19 = l17;
            'blk_12: {
                if l7 != 0 {
                    'blk_13: {
                        if ops::i64_ne(l16, 0i64) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i64_ne(l17, 0i64);
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l20 = ops::i64_add(ops::i64_xor(l16, -1i64), 1i64);
                    s_i64_0 = ops::i64_xor(l17, -1i64);
                    'blk_15: {
                        if ops::i64_eq(l20, 0i64) != 0 {
                            s_i64_1 = 1i64;
                        } else {
                            s_i64_1 = 0i64;
                        }
                    }
                    l21 = ops::i64_add(s_i64_0, s_i64_1);
                    l18 = l20;
                    l19 = l21;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l0, l3, l1, l2, 1i32, 8589980642i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l18, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l19, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_16: {
        if ops::i64_ne(l17, 0i64) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_18: {
                if l7 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i64_gt_u(l16, 255i64);
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_20: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_21: {
                if l7 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i64_gt_u(l16, 4294967295i64);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_23: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_24: {
                if l7 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_25: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_26: {
                if l7 != 0 {
                    'blk_27: {
                        if ops::i64_gt_u(l16, 2147483648i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    'blk_28: {
                        if ops::i64_gt_u(l16, 2147483647i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_29: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            'blk_30: {
                if l7 != 0 {
                    'blk_31: {
                        if ops::i64_gt_u(l16, i64::MIN) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    'blk_32: {
                        if ops::i64_gt_u(l16, 9223372036854775807i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l6, l7, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6e64f4736584_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l10, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 13i32, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 16i32, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 16i32, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 13i32, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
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
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, l14, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980758i64;
                } else {
                    s_i64_0 = 8589980757i64;
                }
            }
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, l15, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 9i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, 8589980698i64, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980752i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980753i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980754i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980755i64;
                                        } else {
                                            s_i64_0 = 8589980756i64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l16 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, l16, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980699i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980700i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980701i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980702i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589980703i64;
                                                } else {
                                                    s_i64_0 = 8589980704i64;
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
            l17 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, l17, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 10i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589982101i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
                    'blk_28: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982102i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982103i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982104i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982105i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982106i64;
                                                        } else {
                                                            s_i64_0 = 8589982107i64;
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
            l18 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 3i32, l18, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 11i32, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 10i32, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589982161i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982162i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982163i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                                    'blk_37: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982164i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                            'blk_38: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982165i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                                    'blk_39: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982166i64;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                                                            'blk_40: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 8589982167i64;
                                                                } else {
                                                                    s_i64_0 = 8589982168i64;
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
            l19 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 4i32, l19, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l9, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l14, host)?;
    l22 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l21, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l13, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
            'blk_42: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                }
            }
            'blk_43: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l21, 0i64, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l21, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l21, 255i64, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, 2147483648i64, 0i64, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_1, 1i32, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, s_i32_1, 2147483647i64, host)?;
                        }
                    }
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    s_i64_0 = 255i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 2147483647i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 4294967295i64;
                                } else {
                                    s_i64_0 = 9223372036854775807i64;
                                }
                            }
                        }
                    }
                }
            }
            l23 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l21, l23, host)?;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 19usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l0, l14, 0i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6e64f4736584(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_6e64f4736584_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fff82636fa6b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_ge_u(l10, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l10, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, 7i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589980730i64;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_11: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i64_0 = 8589980733i64;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_12: {
                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                            s_i64_0 = 8589980734i64;
                                        } else {
                                            s_i64_0 = 8589980735i64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l14 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, l14, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589980779i64;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_14: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589980786i64;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_15: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i64_0 = 8589980787i64;
                                } else {
                                    s_i64_0 = 8589980788i64;
                                }
                            }
                        }
                    }
                }
            }
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 2i32, l15, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_16: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
                    l16 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l13, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 15usize, l0, l13, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, s_i32_1, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    return Ok(());
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, 8589980716i64, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 10i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 3i32, 8589982117i64, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 4i32, 8589982169i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_21: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l10, s_i32_1);
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_23: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l10, s_i32_1);
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_25: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 5i32, 8589982134i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_26: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 6i32, 8589984708i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    vm.deduct_1(host)?;
    'blk_27: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 6i32, 8589982142i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 27usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_28: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 5i32, 8589984707i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 28usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_29: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 5i32, 8589982136i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 29usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_30: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 5i32, 8589992731i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_038eb6453c25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l13: i32 = p13;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l11, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l12, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l13, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l17 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l18 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l19 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l18, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 13i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 6i32, 8589982144i64, l1, l2, l3, l7, l8, l9, l11, l12, l13, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l22 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, l11, l12, l13, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_e2589a28a376_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l57: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 32u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 256i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 1i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l12 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                'blk_4: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l16, 16u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                        l19 = s_i32_0;
                        l20 = 0i32;
                        'blk_5: {
                            'blk_6: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l20, l19) != 0 {
                                    break 'blk_5;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                                l21 = s_i32_0;
                                'blk_7: {
                                    s_i32_8 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                                }
                                l20 = ops::i32_add(l20, 1i32);
                                continue 'blk_6;
                                break 'blk_6;
                            }
                        }
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                'blk_11: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_8 = ops::i32_load(vm, 0, l26, 16u32)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_14: {
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                'blk_15: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 20u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                        l34 = s_i32_0;
                        l35 = 0i32;
                        'blk_16: {
                            'blk_17: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l35, l34) != 0 {
                                    break 'blk_16;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                                l36 = s_i32_0;
                                'blk_18: {
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, l36, host)?;
                                }
                                l35 = ops::i32_add(l35, 1i32);
                                continue 'blk_17;
                                break 'blk_17;
                            }
                        }
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 0i32, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store(vm, 0, l42, 4u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    s_i32_0 = ops::i32_load(vm, 0, l3, 56u32)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
    l46 = s_i32_0;
    l47 = 0i32;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l47, l46) != 0 {
                break 'blk_19;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
            l48 = s_i32_0;
            'blk_21: {
                s_i32_1 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                s_i32_0 = l7;
                'blk_22: {
                    if s_i32_1 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_11 = ops::i32_load(vm, 0, l48, 8u32)?;
                s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                s_i32_10 = ops::i32_load(vm, 0, l48, 16u32)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l7, l1, l2, l43, l5, l6, l8, l9, l10, l11, s_i32_10, host)?;
            }
            l47 = ops::i32_add(l47, 1i32);
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    l52 = s_i32_0;
    l53 = 0i32;
    'blk_23: {
        'blk_24: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l53, l52) != 0 {
                break 'blk_23;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l51, ops::i32_mul(l53, 4i32)), 0u32)?;
            l54 = s_i32_0;
            'blk_25: {
                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                'blk_26: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l54, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l49, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l53 = ops::i32_add(l53, 1i32);
            continue 'blk_24;
            break 'blk_24;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l49, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    l56 = s_i32_0;
    l57 = 0i64;
    'blk_27: {
        'blk_28: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l56, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l57, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_27;
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l58 = s_i32_3;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l59 = s_i32_4;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l56, l57, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l55, l57, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l7, l1, l2, l58, l59, l5, l6, l8, l9, l10, l11, s_i32_11, s_i32_12, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l57, 1i64, host)?;
            l57 = s_i64_0;
            continue 'blk_28;
            break 'blk_28;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 24u32)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 28u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
        }
    }
    l60 = 0i64;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_30;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l6, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            l62 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l61, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
            l63 = 1i32;
            'blk_32: {
                'blk_33: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_34: {
                        if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = l63;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_32;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l6, l60, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l62, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            'blk_36: {
                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l64, 12u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l60, 1i64, host)?;
                            l60 = s_i64_0;
                        } else {
                            l63 = 0i32;
                        }
                    }
                    continue 'blk_33;
                    break 'blk_33;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l10, host)?;
    l65 = s_i32_0;
    l66 = l65;
    s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    l68 = s_i32_0;
    l69 = 0i32;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l69, l68) != 0 {
                break 'blk_37;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l67, ops::i32_mul(l69, 4i32)), 0u32)?;
            l70 = s_i32_0;
            'blk_39: {
                s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l70, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            }
            l69 = ops::i32_add(l69, 1i32);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e2589a28a376(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e2589a28a376_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dd025f189f8f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 19i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            'blk_2: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 20i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            'blk_4: {
                if ops::i64_eq(l3, 1i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 15i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l3, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 24i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, s_i32_1, l3, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_7a2ddcbe4f0a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    l5 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l6 = s_i32_0;
            l7 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                    l11 = s_i32_0;
                    'blk_5: {
                        vm.enter_call()?;
                        let __call_res = Self::f_7a2ddcbe4f0a(vm, dispatch, g_map, c_map, l11, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
            l5 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l12 = s_i32_0;
    l13 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l14 = s_i32_0;
            l15 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_9: {
                        s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l20 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_7a2ddcbe4f0a(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l21 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                        l22 = s_i32_1;
                        ops::i32_store(vm, 0, l22, 0u32, l20)?;
                        ops::i32_store(vm, 0, l22, 4u32, l21)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, l22, host)?;
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l13 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l23 = s_i32_0;
    l24 = l23;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l25 = s_i32_0;
            l26 = l23;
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
                        s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
                        l32 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
                        l33 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l34 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 16u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_7a2ddcbe4f0a(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l35 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                        l36 = s_i32_1;
                        ops::i32_store(vm, 0, l36, 0u32, l31)?;
                        ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                        ops::i32_store(vm, 0, l36, 8u32, l33)?;
                        ops::i32_store(vm, 0, l36, 12u32, l34)?;
                        ops::i32_store(vm, 0, l36, 16u32, l35)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l25, l36, host)?;
                    }
                    l29 = ops::i32_add(l29, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
            l24 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 16i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                    'blk_16: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
            l37 = l1;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_6 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_10 = ops::i32_load(vm, 0, l0, 40u32)?;
    let __t0 = l2;
    let __t1 = s_i32_1;
    let __t2 = s_i32_2;
    let __t3 = s_i32_3;
    let __t4 = s_i32_4;
    let __t5 = l37;
    let __t6 = s_i32_6;
    let __t7 = l5;
    let __t8 = l13;
    let __t9 = l24;
    let __t10 = s_i32_10;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_7a2ddcbe4f0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7a2ddcbe4f0a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3b8878d045db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l6 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    l7 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 0u32)?;
                    l8 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    l9 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, l10, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                    l3 = s_i64_0;
                } else {
                    l5 = 1i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = 0i32;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_5: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_2, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, s_i64_1, s_i32_2, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l12 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l13 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
            l14 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l13, 0u32)?;
            l15 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l4, l16, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_7: {
                if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l11 = 1i32;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l3, host)?;
    l17 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l17, 8u32)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_2, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, s_i64_1, s_i32_2, host)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 26i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l19, 16u32, 8029462248218124127i64)?;
    ops::i32_store8(vm, 0, l19, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l19, 25u32, 95i32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l19, s_i32_1, host)?;
    l20 = s_i32_0;
    l21 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    l22 = s_i32_0;
    l23 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
    l24 = s_i32_0;
    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
    ops::i32_store(vm, 0, l24, 4u32, l22)?;
    ops::i32_store(vm, 0, l24, 8u32, l23)?;
    l25 = l24;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l25, host)?;
    l26 = s_i32_0;
    l27 = 0i32;
    l28 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
    l30 = s_i32_0;
    ops::i32_store8(vm, 0, l30, 0u32, l28)?;
    ops::i32_store(vm, 0, l30, 4u32, l29)?;
    l31 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l32 = s_i32_0;
    l33 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l4, host)?;
    l34 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    l37 = l26;
    l38 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
    l39 = s_i32_0;
    ops::i32_store8(vm, 0, l39, 0u32, l27)?;
    ops::i32_store(vm, 0, l39, 4u32, l31)?;
    ops::i32_store(vm, 0, l39, 8u32, l32)?;
    ops::i32_store(vm, 0, l39, 12u32, l33)?;
    ops::i32_store(vm, 0, l39, 16u32, l34)?;
    ops::i32_store(vm, 0, l39, 20u32, l36)?;
    ops::i32_store(vm, 0, l39, 24u32, l37)?;
    ops::i32_store8(vm, 0, l39, 28u32, l38)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l41 = s_i32_0;
    l42 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l42)) != 0 {
                break 'blk_10;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l18, host)?;
            l18 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_12: {
                if ops::i64_ge_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l18, 1i64, host)?;
                    l18 = s_i64_0;
                    l42 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l18, host)?;
                    l43 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l41, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                    l18 = s_i64_0;
                }
            }
            continue 'blk_11;
            break 'blk_11;
        }
    }
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l44 = s_i32_3;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l45 = s_i32_4;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l46 = s_i32_6;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l47 = s_i32_7;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l48 = s_i32_8;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l49 = s_i32_9;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    l50 = l40;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
    l51 = s_i32_10;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 16u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 15i32, 0i32, s_i32_2, l44, l45, s_i32_5, l46, l47, l48, l49, l51, host)?;
    l52 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l53 = s_i32_3;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l54 = s_i32_4;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l55 = s_i32_6;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l41, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l56 = s_i32_8;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l57 = s_i32_9;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l58 = s_i32_10;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 16i32, 0i32, s_i32_2, l53, l54, l25, l55, s_i32_7, l56, l57, l58, host)?;
    l59 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l60 = s_i32_3;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l61 = s_i32_4;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l62 = s_i32_6;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l52;
    l64 = l59;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
    l65 = s_i32_7;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l65, 16u32, l63)?;
    ops::i32_store(vm, 0, l65, 20u32, l64)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l66 = s_i32_8;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l67 = s_i32_9;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l68 = s_i32_10;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 18usize, 17i32, 0i32, s_i32_2, l60, l61, s_i32_5, l62, l65, l66, l67, l68, host)?;
    l69 = s_i32_0;
    l70 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_acbb18848c08(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l5 = 1i32;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                    l3 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                    l6 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l3 = s_i64_0;
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 0i32, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l9 = l10;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_5: {
                        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, s_i64_1, s_i32_2, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l3, host)?;
                            l11 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                            l12 = s_i32_0;
                            l7 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                            l3 = s_i64_0;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    l13 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 0u32)?;
                    l14 = s_i32_1;
                    l15 = l7;
                    l16 = l8;
                    l17 = l9;
                    s_i32_1 = ops::i32_load(vm, 0, l13, 0u32)?;
                    l18 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l19, 4u32, l15)?;
                    ops::i32_store(vm, 0, l19, 8u32, l16)?;
                    ops::i32_store(vm, 0, l19, 12u32, l17)?;
                    ops::i32_store(vm, 0, l19, 16u32, l18)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l19, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l13, 8u32)?;
                    l3 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
    l3 = s_i64_0;
    l20 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 16u32, l22)?;
    l21 = l23;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_7: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
            l3 = s_i64_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l24 = s_i32_0;
            l20 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l25)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            l21 = l27;
            s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
            l3 = s_i64_0;
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_2, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 10usize, l0, l3, s_i32_2, host)?;
    l3 = s_i64_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l28 = s_i32_3;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l29 = s_i32_4;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l30 = s_i32_6;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l31 = s_i32_8;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l32 = s_i32_10;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, 39i32, l20, s_i32_2, l28, l29, s_i32_5, l30, l21, l31, s_i32_9, l32, host)?;
    l33 = s_i32_0;
    l34 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_5dbf6c4256d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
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
    let mut l137: i64 = 0i64;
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
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l4 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 0i32, 1i32, l5, host)?;
            l6 = s_i32_0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l10 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 0i32, 0i32, l11, host)?;
            l12 = s_i32_0;
            l13 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 65536i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l18 = s_i32_0;
            l19 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l16, 12u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_4;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_6;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_7;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_8;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_9;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_10;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 1i32, ops::i32_or(l17, l18), s_i32_2, s_i32_3, l20, s_i32_5, l21, l22, l23, l24, l25, host)?;
            l26 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            l27 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l19)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l31 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_4;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_6;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_7;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_8;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_9;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_10;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 2i32, 0i32, s_i32_2, s_i32_3, l32, s_i32_5, l33, l34, l35, l36, l37, host)?;
            l38 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
            l39 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l31)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l1, host)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l44 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l43, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l44, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l45 = 1i32;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_3;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_6;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_7;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_8;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_9;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_10;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 3i32, 0i32, s_i32_2, l46, l44, s_i32_5, l47, l48, l49, l50, l51, host)?;
                    l52 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l42, 16u32)?;
                    l53 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l45)?;
                    ops::i32_store(vm, 0, l54, 4u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_eq(l43, s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l56 = 1i32;
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l44, 0i64, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_3;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_4;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_6;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_7;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_8;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_9;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_10;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 4i32, 0i32, s_i32_2, l57, l58, s_i32_5, l59, l60, l61, l62, l63, host)?;
                    l64 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l42, 16u32)?;
                    l65 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l56)?;
                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    return Ok(l67);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_14: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l3, host)?;
            l68 = s_i32_0;
            l69 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l68, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l70 = s_i32_2;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 5i32, s_i32_1, l70, host)?;
            l71 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l68, 8u32)?;
            l72 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l69)?;
            ops::i32_store(vm, 0, l73, 4u32, l71)?;
            ops::i64_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            return Ok(l74);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l3, host)?;
            l75 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l75, 8u32)?;
            l76 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, 4i64, host)?;
            l77 = s_i32_0;
            l78 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l78)) != 0 {
                        break 'blk_16;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l76, host)?;
                    l76 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_18: {
                        if ops::i64_ge_u(l76, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l76, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_19: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l76, 1i64, host)?;
                            l76 = s_i64_0;
                            l78 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l76, host)?;
                            l79 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l79, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l77, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                            l76 = s_i64_0;
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l80 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_3;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_4;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l75, 0u32)?;
            l83 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l84 = s_i32_6;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 16u32, l83)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l77, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_8;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l86 = s_i32_9;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_10;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 6i32, 0i32, s_i32_2, l81, l82, s_i32_5, l84, s_i32_7, l85, l86, l87, host)?;
            l88 = s_i32_0;
            l89 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l80)?;
            ops::i32_store(vm, 0, l90, 4u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_20: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l0, l3, host)?;
            vm.deduct_1(host)?;
            l92 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l92, 0u32)?;
            l93 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l92, 8u32)?;
            l94 = s_i64_0;
            l95 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    'blk_23: {
                        if ops::i64_lt_u(l95, l93) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l0, l94, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_21;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 23usize, l0, l94, host)?;
                    l94 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l95, 1i64, host)?;
                    l95 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l93, host)?;
            l96 = s_i32_0;
            l97 = 0i64;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l97, l93)) != 0 {
                        break 'blk_24;
                    }
                    'blk_26: {
                        if ops::i64_gt_u(l97, 0i64) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 24usize, l0, l94, s_i32_2, host)?;
                            l94 = s_i64_0;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l94, host)?;
                    l98 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l98, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l96, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
                    l94 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l97, 1i64, host)?;
                    l97 = s_i64_0;
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 24usize, l0, l94, s_i32_2, host)?;
            l94 = s_i64_0;
            l99 = 1i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l96, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 7i32, 0i32, s_i32_2, host)?;
            l100 = s_i32_0;
            l101 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store8(vm, 0, l102, 0u32, l99)?;
            ops::i32_store(vm, 0, l102, 4u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    vm.deduct_1(host)?;
    'blk_27: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l3, host)?;
            l104 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l104, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l0, s_i64_1, host)?;
            l105 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l105, 0u32)?;
            'blk_28: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l106 = 1i32;
            s_i64_1 = ops::i64_load(vm, 0, l105, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 25usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l104, 0u32)?;
            l107 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l108 = s_i32_2;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 16u32, l107)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 8i32, s_i32_1, l108, host)?;
            l109 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l105, 8u32)?;
            l110 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store8(vm, 0, l111, 0u32, l106)?;
            ops::i32_store(vm, 0, l111, 4u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
            l112 = l111;
            return Ok(l112);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_29: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l3, host)?;
            l113 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l113, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l0, s_i64_1, host)?;
            l114 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l114, 0u32)?;
            'blk_30: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l114, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l115 = s_i32_0;
            l116 = 1i32;
            s_i64_1 = ops::i64_load(vm, 0, l114, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 25usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l113, 0u32)?;
            l117 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l115, 0u32)?;
            l118 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l119 = s_i32_2;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l119, 16u32, l117)?;
            ops::i32_store(vm, 0, l119, 20u32, l118)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 9i32, s_i32_1, l119, host)?;
            l120 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l115, 8u32)?;
            l121 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store8(vm, 0, l122, 0u32, l116)?;
            ops::i32_store(vm, 0, l122, 4u32, l120)?;
            ops::i64_store(vm, 0, l122, 8u32, l121)?;
            l123 = l122;
            return Ok(l123);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_31: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l3, host)?;
            l124 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l124, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l125 = s_i32_0;
            l126 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_3;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l128 = s_i32_4;
            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
            ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l124, 0u32)?;
            l129 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l130 = s_i32_6;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l130, 16u32, l129)?;
            s_i32_7 = ops::i32_load(vm, 0, l125, 0u32)?;
            l131 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l132 = s_i32_7;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 16u32, l131)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l133 = s_i32_8;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l134 = s_i32_9;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l135 = s_i32_10;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 10i32, 0i32, s_i32_2, l127, l128, s_i32_5, l130, l132, l133, l134, l135, host)?;
            l136 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l125, 8u32)?;
            l137 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store8(vm, 0, l138, 0u32, l126)?;
            ops::i32_store(vm, 0, l138, 4u32, l136)?;
            ops::i64_store(vm, 0, l138, 8u32, l137)?;
            l139 = l138;
            return Ok(l139);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_32: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l3, host)?;
            l140 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            l141 = l142;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_33: {
                if ops::i64_lt_u(l140, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l140, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l140, 1i64, host)?;
                    l140 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l140, host)?;
                    l143 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l143, 0u32)?;
                    l144 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                    ops::i32_store(vm, 0, l145, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l145, 16u32, l144)?;
                    l141 = l145;
                    s_i64_0 = ops::i64_load(vm, 0, l143, 8u32)?;
                    l140 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l0, l140, host)?;
            l146 = s_i32_0;
            l147 = 1i32;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l148 = s_i32_3;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l149 = s_i32_4;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l146, 0u32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l150 = s_i32_7;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l151 = s_i32_8;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l152 = s_i32_9;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l153 = s_i32_10;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, 11i32, 0i32, s_i32_2, l148, l149, s_i32_5, l141, l150, l151, l152, l153, host)?;
            l154 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l146, 8u32)?;
            l155 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l147)?;
            ops::i32_store(vm, 0, l156, 4u32, l154)?;
            ops::i64_store(vm, 0, l156, 8u32, l155)?;
            l157 = l156;
            return Ok(l157);
        } else {
        }
    }
    l158 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 27usize, host)?;
    l159 = s_i32_0;
    l160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l161 = s_i32_0;
    ops::i32_store8(vm, 0, l161, 0u32, l158)?;
    ops::i32_store(vm, 0, l161, 4u32, l159)?;
    ops::i64_store(vm, 0, l161, 8u32, l160)?;
    l162 = l161;
    return Ok(l162);
    }

    #[inline(never)]
    pub fn f_03164cd073e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l3 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l3, 0u32)?;
            l4 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_2;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 25i32, l1, l5, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l10 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l11 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l10, 0u32)?;
            l12 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l11, 0u32)?;
            l13 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l14 = s_i32_2;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l12)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 26i32, l1, l14, host)?;
            l15 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l19 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l20 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l21 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l19, 0u32)?;
            l22 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l20, 0u32)?;
            l23 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l21, 0u32)?;
            l24 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l25 = s_i32_2;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l25, 16u32, l22)?;
            ops::i32_store(vm, 0, l25, 20u32, l23)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, 27i32, l1, l25, host)?;
            l26 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l27 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l30 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l30, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l31 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_3;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_4;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l31, 0u32)?;
            l34 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l35 = s_i32_6;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l34)?;
            s_i32_7 = ops::i32_load(vm, 0, l30, 0u32)?;
            l36 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l37 = s_i32_7;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 16u32, l36)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_8;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_9;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_10;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 28i32, 0i32, s_i32_2, l32, l33, s_i32_5, l35, l37, l38, l39, l40, host)?;
            l41 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l2, host)?;
            l45 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
            l46 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 13usize, 4i64, host)?;
            l47 = s_i32_0;
            l48 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l48)) != 0 {
                        break 'blk_6;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 14usize, l0, l46, host)?;
                    l46 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_8: {
                        if ops::i64_ge_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l46, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l46, 1i64, host)?;
                            l46 = s_i64_0;
                            l48 = 1i32;
                        } else {
                            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 17usize, l0, l46, s_i32_2, host)?;
                            l46 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, l46, host)?;
                            l49 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l49, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                            l50 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l51 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l52 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l53 = s_i32_1;
                            ops::i32_store(vm, 0, l53, 0u32, l51)?;
                            ops::i32_store(vm, 0, l53, 4u32, l52)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l47, l53, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                            l46 = s_i64_0;
                        }
                    }
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            'blk_10: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l54 = s_i32_3;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_4;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = ops::i32_load(vm, 0, l45, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l56 = s_i32_6;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_7;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l47, host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_9;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_10;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 29i32, 0i32, s_i32_2, l54, l55, s_i32_5, l56, l57, s_i32_8, l58, l59, host)?;
            l60 = s_i32_0;
            l61 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l64 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l64, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l65 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l65, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_4;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_6;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l64, 0u32)?;
            l68 = s_i32_7;
            vm.deduct_1(host)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l69 = s_i32_7;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l68)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l70 = s_i32_8;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_9;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_10;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 30i32, 0i32, s_i32_2, s_i32_3, l66, s_i32_5, l67, l69, l70, l71, l72, host)?;
            l73 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l65, 8u32)?;
            l74 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_12: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l77 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l77, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l78 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l78, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l79 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l78, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l80 = s_i32_4;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_6;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l77, 0u32)?;
            l82 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l79, 0u32)?;
            l83 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l84 = s_i32_7;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 16u32, l82)?;
            ops::i32_store(vm, 0, l84, 20u32, l83)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_8;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l86 = s_i32_9;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_10;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 31i32, 0i32, s_i32_2, s_i32_3, l80, s_i32_5, l81, l84, l85, l86, l87, host)?;
            l88 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
            l89 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            l91 = l90;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l91));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_13: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l2, host)?;
            l92 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l92, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
            l93 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l93, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 14usize, l0, s_i64_1, host)?;
            l94 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l95 = l96;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_14: {
                if ops::i64_lt_u(l94, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l94, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l94, 1i64, host)?;
                    vm.deduct_1(host)?;
                    l94 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l94, host)?;
                    vm.deduct_1(host)?;
                    l97 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 16u32, l98)?;
                    l95 = l99;
                    s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
                    l94 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l93, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l100 = s_i32_4;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l92, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l101 = s_i32_6;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l102 = s_i32_8;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l103 = s_i32_9;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l104 = s_i32_10;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 32i32, 0i32, s_i32_2, s_i32_3, l100, s_i32_5, l101, l95, l102, l103, l104, host)?;
            l105 = s_i32_0;
            l106 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l108));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_16: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
            l109 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l110 = s_i32_3;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l111 = s_i32_4;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l109, 0u32)?;
            l112 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l113 = s_i32_6;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 16u32, l112)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l114 = s_i32_7;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l115 = s_i32_8;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l116 = s_i32_9;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l117 = s_i32_10;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, 33i32, 0i32, s_i32_2, l110, l111, s_i32_5, l113, l114, l115, l116, l117, host)?;
            l118 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l109, 8u32)?;
            l119 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, l118)?;
            ops::i64_store(vm, 0, l120, 8u32, l119)?;
            l121 = l120;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l121));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_18: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_19: {
                        if ops::i32_eq(l1, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l1, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            l122 = l2;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_21: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l122, host)?;
                    l127 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l127, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                    l128 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                    l125 = s_i32_0;
                    vm.deduct_1(host)?;
                    l126 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                    l123 = s_i32_0;
                    l124 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l128, 8u32)?;
                    l122 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l122, host)?;
                    l129 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l129, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                    l123 = s_i32_0;
                    vm.deduct_1(host)?;
                    l124 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
                    l125 = s_i32_0;
                    l126 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l130, 8u32)?;
                    l122 = s_i64_0;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_22: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = 34i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_23: {
                        if ops::i32_eq(l1, s_i32_1) != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            'blk_24: {
                                if ops::i32_eq(l1, s_i32_1) != 0 {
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
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l132 = s_i32_3;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l133 = s_i32_4;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            s_i32_0 = l131;
            s_i32_1 = 0i32;
            s_i32_3 = l132;
            s_i32_4 = l133;
            'blk_25: {
                if ops::i32_eqz(l124) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l134 = l123;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l135 = s_i32_6;
            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
            ops::i32_store(vm, 0, l135, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l135, 16u32, l134)?;
            s_i32_6 = l135;
            'blk_26: {
                if ops::i32_eqz(l126) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l136 = l125;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l137 = s_i32_7;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 16u32, l136)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l138 = s_i32_8;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l139 = s_i32_9;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l140 = s_i32_10;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, l137, l138, l139, l140, host)?;
            l141 = s_i32_0;
            l142 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i32_store(vm, 0, l143, 0u32, l141)?;
            ops::i64_store(vm, 0, l143, 8u32, l142)?;
            l144 = l143;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l144));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_27: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l1, s_i32_1);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l145 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_29: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = 38i32;
                } else {
                    vm.deduct_1(host)?;
                    s_i32_0 = 40i32;
                }
            }
            l146 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l145, 0u32)?;
            l147 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l148 = s_i32_2;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l148, 16u32, l147)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l146, 0i32, l148, host)?;
            l149 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l145, 8u32)?;
            l150 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, l149)?;
            ops::i64_store(vm, 0, l151, 8u32, l150)?;
            l152 = l151;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l152));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_30: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            let __t0 = l0;
            let __t1 = l2;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 21usize, __t0, __t1);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_03164cd073e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_03164cd073e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4f9f971cf604(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 2i64, host)?;
            l8 = s_i64_0;
            l9 = l2;
            l10 = l3;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l8)?;
            ops::i64_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store8(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l14 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
            l15 = s_i64_0;
            l16 = l2;
            l17 = l3;
            l18 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l15)?;
            ops::i64_store(vm, 0, l19, 8u32, l16)?;
            ops::i64_store(vm, 0, l19, 16u32, l17)?;
            ops::i32_store8(vm, 0, l19, 24u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l21, 16u32)?;
            l22 = s_i64_0;
            l23 = l2;
            l24 = l3;
            l25 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l22)?;
            ops::i64_store(vm, 0, l26, 8u32, l23)?;
            ops::i64_store(vm, 0, l26, 16u32, l24)?;
            ops::i32_store8(vm, 0, l26, 24u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l1, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            l29 = s_i64_0;
            l30 = l2;
            l31 = l3;
            l32 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l29)?;
            ops::i64_store(vm, 0, l33, 8u32, l30)?;
            ops::i64_store(vm, 0, l33, 16u32, l31)?;
            ops::i32_store8(vm, 0, l33, 24u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l1, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l35, 16u32)?;
            l36 = s_i64_0;
            l37 = l2;
            l38 = l3;
            l39 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l40 = s_i32_0;
            ops::i64_store(vm, 0, l40, 0u32, l36)?;
            ops::i64_store(vm, 0, l40, 8u32, l37)?;
            ops::i64_store(vm, 0, l40, 16u32, l38)?;
            ops::i32_store8(vm, 0, l40, 24u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l42 = s_i64_0;
            l43 = l2;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
            l44 = s_i64_0;
            l45 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l46 = s_i32_0;
            ops::i64_store(vm, 0, l46, 0u32, l42)?;
            ops::i64_store(vm, 0, l46, 8u32, l43)?;
            ops::i64_store(vm, 0, l46, 16u32, l44)?;
            ops::i32_store8(vm, 0, l46, 24u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_10: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            'blk_11: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l48 = s_i64_0;
            l49 = l2;
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l3, 1i64, host)?;
            l50 = s_i64_0;
            l51 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l48)?;
            ops::i64_store(vm, 0, l52, 8u32, l49)?;
            ops::i64_store(vm, 0, l52, 16u32, l50)?;
            ops::i32_store8(vm, 0, l52, 24u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_12: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
            vm.deduct_1(host)?;
            l55 = s_i64_0;
            l56 = l3;
            l57 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l58 = s_i32_0;
            ops::i64_store(vm, 0, l58, 0u32, l54)?;
            ops::i64_store(vm, 0, l58, 8u32, l55)?;
            ops::i64_store(vm, 0, l58, 16u32, l56)?;
            ops::i32_store8(vm, 0, l58, 24u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_13: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l60 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l2, 1i64, host)?;
            l61 = s_i64_0;
            l62 = l3;
            l63 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l64 = s_i32_0;
            ops::i64_store(vm, 0, l64, 0u32, l60)?;
            ops::i64_store(vm, 0, l64, 8u32, l61)?;
            ops::i64_store(vm, 0, l64, 16u32, l62)?;
            ops::i32_store8(vm, 0, l64, 24u32, l63)?;
            l65 = l64;
            return Ok(l65);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_14: {
        if ops::i64_gt_u(l3, 0i64) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l66 = s_i64_0;
            l67 = l2;
            l68 = l3;
            l69 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l70 = s_i32_0;
            ops::i64_store(vm, 0, l70, 0u32, l66)?;
            ops::i64_store(vm, 0, l70, 8u32, l67)?;
            ops::i64_store(vm, 0, l70, 16u32, l68)?;
            ops::i32_store8(vm, 0, l70, 24u32, l69)?;
            l71 = l70;
            return Ok(l71);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            l72 = s_i64_0;
            l73 = l2;
            l74 = l3;
            l75 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l76 = s_i32_0;
            ops::i64_store(vm, 0, l76, 0u32, l72)?;
            ops::i64_store(vm, 0, l76, 8u32, l73)?;
            ops::i64_store(vm, 0, l76, 16u32, l74)?;
            ops::i32_store8(vm, 0, l76, 24u32, l75)?;
            l77 = l76;
            return Ok(l77);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_16: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, s_i64_1, host)?;
            l78 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_17: {
                if ops::i64_lt_u(l78, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l78, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l78, 1i64, host)?;
                    l79 = s_i64_0;
                    l80 = l2;
                    l81 = l3;
                    l82 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l79)?;
                    ops::i64_store(vm, 0, l83, 8u32, l80)?;
                    ops::i64_store(vm, 0, l83, 16u32, l81)?;
                    ops::i32_store8(vm, 0, l83, 24u32, l82)?;
                    l84 = l83;
                    return Ok(l84);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l78, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_19: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = l87;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                } else {
                    s_i32_0 = l86;
                }
            }
            l88 = s_i32_0;
            s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l89 = s_i32_4;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l90 = s_i32_5;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l91 = s_i32_7;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l92 = s_i32_8;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l93 = s_i32_9;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l94 = s_i32_10;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l95 = s_i32_11;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, 16i32, 0i32, s_i32_3, l89, l90, l88, l91, l92, l93, l94, l95, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l6, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
            l96 = s_i64_0;
            l97 = l2;
            l98 = l3;
            l99 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l100 = s_i32_0;
            ops::i64_store(vm, 0, l100, 0u32, l96)?;
            ops::i64_store(vm, 0, l100, 8u32, l97)?;
            ops::i64_store(vm, 0, l100, 16u32, l98)?;
            ops::i32_store8(vm, 0, l100, 24u32, l99)?;
            l101 = l100;
            return Ok(l101);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l102 = s_i64_0;
    l103 = l2;
    l104 = l3;
    l105 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l106 = s_i32_0;
    ops::i64_store(vm, 0, l106, 0u32, l102)?;
    ops::i64_store(vm, 0, l106, 8u32, l103)?;
    ops::i64_store(vm, 0, l106, 16u32, l104)?;
    ops::i32_store8(vm, 0, l106, 24u32, l105)?;
    l107 = l106;
    return Ok(l107);
    }

    #[inline(never)]
    pub fn f_4a65b6414533(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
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
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l9 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l10 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l11 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            l13 = s_i32_1;
            s_i32_1 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            l14 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
            l15 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
            l16 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
            l17 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i32_store8(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 1u32, l14)?;
            ops::i32_store(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l18, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l19 = s_i64_0;
            return Ok(l19);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l20 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l21 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l21, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l22 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
            l23 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l25)) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l23, host)?;
                    l23 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_5: {
                        if ops::i64_ge_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l23, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l23, 1i64, host)?;
                            l23 = s_i64_0;
                            l25 = 1i32;
                        } else {
                            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l0, l23, s_i32_2, host)?;
                            l23 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l23, host)?;
                            l26 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l26, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
                            l27 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                            l28 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                            l29 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                            l30 = s_i32_1;
                            ops::i32_store(vm, 0, l30, 0u32, l28)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l24, l30, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                            l23 = s_i64_0;
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
            'blk_7: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            l31 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
            l32 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
            l33 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l24, host)?;
            l34 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l35 = s_i32_1;
            ops::i32_store8(vm, 0, l35, 0u32, l31)?;
            ops::i32_store(vm, 0, l35, 4u32, l32)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, l35, host)?;
            l36 = l23;
            return Ok(l36);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l37 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l38 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l39 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 8u32)?;
            l40 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
            l41 = s_i32_0;
            l42 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l42)) != 0 {
                        break 'blk_9;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l40, host)?;
                    l40 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_11: {
                        if ops::i64_ge_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_12: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l40, 1i64, host)?;
                            l40 = s_i64_0;
                            l42 = 1i32;
                        } else {
                            s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l0, l40, s_i32_2, host)?;
                            l40 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l40, host)?;
                            l40 = s_i64_0;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 0i32, host)?;
                            l44 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l40, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l40, 1i64, host)?;
                                    l40 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l40, host)?;
                                    l45 = s_i32_0;
                                    l43 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                    l44 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                                    l40 = s_i64_0;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l40, host)?;
                            l46 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                            l47 = s_i32_1;
                            l48 = l43;
                            l49 = l44;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                            l50 = s_i32_1;
                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l41, l50, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
                            l40 = s_i64_0;
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            l51 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
            l52 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
            l53 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
            l54 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l55 = s_i32_1;
            ops::i32_store8(vm, 0, l55, 0u32, l51)?;
            ops::i32_store(vm, 0, l55, 4u32, l52)?;
            ops::i32_store(vm, 0, l55, 8u32, l53)?;
            ops::i32_store(vm, 0, l55, 12u32, l54)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, l55, host)?;
            l56 = l40;
            return Ok(l56);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            l57 = ops::i32_eq(l2, s_i32_1);
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l58 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
            l59 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_1, host)?;
            l60 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l60, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l61 = s_i32_0;
            l62 = l57;
            s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
            l63 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l59, 0u32)?;
            l64 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l60, 0u32)?;
            l65 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l61, 0u32)?;
            l66 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
            l67 = s_i32_1;
            ops::i32_store8(vm, 0, l67, 0u32, l62)?;
            ops::i32_store(vm, 0, l67, 4u32, l63)?;
            ops::i32_store(vm, 0, l67, 8u32, l64)?;
            ops::i32_store(vm, 0, l67, 12u32, l65)?;
            ops::i32_store(vm, 0, l67, 16u32, l66)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l6, l67, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
            l68 = s_i64_0;
            return Ok(l68);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_17: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l0, l1, host)?;
            l69 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l69, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l69, 8u32)?;
            l70 = s_i64_0;
            return Ok(l70);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_e9947f2c57e7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l2, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l7, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            s_i32_0 = l0;
            'blk_3: {
                if ops::i32_eq(l2, s_i32_2) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            s_i32_0 = l0;
            'blk_4: {
                if ops::i32_eq(l2, s_i32_2) != 0 {
                    s_i32_1 = l7;
                } else {
                    s_i32_1 = l6;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
            s_i32_0 = l0;
            'blk_5: {
                if ops::i32_eq(l2, s_i32_2) != 0 {
                    s_i32_1 = l6;
                } else {
                    s_i32_1 = l5;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l4, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l3, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l3, l7, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, 2147483648i64, 0i64, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, 1i32, s_i32_3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, s_i32_1, 2147483647i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    let __t0 = l0;
    let __t1 = l3;
    let __t2 = 0i32;
    return dispatch.tail_step_p_i32_i32_i32_ret_void(c_map, 8usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_e9947f2c57e7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e9947f2c57e7_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0185cdcea1b2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l7, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l3, l7, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l3, 7i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, -1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l3, 0i32, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l3, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = 255i64;
        } else {
            s_i64_0 = 4294967295i64;
        }
    }
    l9 = s_i64_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, l9, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l4, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    let __t0 = l0;
    let __t1 = l3;
    let __t2 = 0i32;
    return dispatch.tail_step_p_i32_i32_i32_ret_void(c_map, 8usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_0185cdcea1b2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_0185cdcea1b2_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e7fa9ef21ce9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, s_i32_1, host)?;
    l14 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 10i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, 8589982122i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 11i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, 8589982170i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 8i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, 8589980721i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 9i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, 8589980773i64, l14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, 6i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, 8589980700i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 1i32, 8589980723i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l9, host)?;
    l17 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l11, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l0, l9, l10, l11, l15, l16, l17, host)?;
        } else {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 17usize, l0, l9, l10, l11, l15, l16, l17, host)?;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e7fa9ef21ce9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e7fa9ef21ce9_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_87a928d1e97f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 4i32, 8589982173i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589982127i64;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589982129i64;
                        } else {
                            s_i64_0 = 8589982128i64;
                        }
                    }
                }
            }
            l14 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 3i32, l14, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589980724i64;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589980726i64;
                        } else {
                            s_i64_0 = 8589980725i64;
                        }
                    }
                }
            }
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 1i32, l15, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589980792i64;
                } else {
                    s_i64_0 = 8589980793i64;
                }
            }
            l16 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 2i32, l16, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l19 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, l17, 0i64, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l11, 1i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l11, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l18, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l11, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l11, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l11, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l18, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l11, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, l17, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_12: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                            l20 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l20, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, l17, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, l17, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                        }
                    }
                }
            }
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 16usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host)?;
            s_i32_0 = l0;
            'blk_13: {
                if ops::i32_eq(l10, s_i32_2) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l18, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l19, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_87a928d1e97f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_87a928d1e97f_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_76dc14dcef56_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = p14;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, 13i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l4, l5, 6i32, 8589982143i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, 0i64, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l16 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, 17i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                    l17 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, 0i64, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l20 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l18, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l19, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l20, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, s_i32_0, 0i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l23 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l22, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l23, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l22, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l22, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 1i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 15usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, 0i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l21, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, l23, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_76dc14dcef56(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_76dc14dcef56_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e802fd85f691_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 5i32, 8589982139i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 6i32, 8589982145i64, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
    l20 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l14, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l14, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 4i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l18, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 1i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 1i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l20, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l14, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 1i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e802fd85f691(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e802fd85f691_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bf36dddf0c44_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = p14;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 14i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 5i32, 8589982140i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, 13i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l6, l4, l5, 6i32, 8589982146i64, l1, l2, l3, l7, l8, l9, l13, l14, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l19 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 16i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l19, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 10usize, l0, s_i32_1, 1i64, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l18, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_bf36dddf0c44(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_bf36dddf0c44_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_80f720b2ef63_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l11 = s_i32_0;
    s_i32_3 = ops::i32_load(vm, 0, l10, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 24i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, ops::i64_extend_i32_u(l13), host)?;
    l14 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l14, s_i32_1, host)?;
    l15 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_3: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l1, l2, l3, s_i32_3, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_6: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 10usize, l0, l1, l2, l5, l7, l8, 3i32, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, l15, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l14, 20u32)?;
    l18 = s_i32_0;
    l19 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 13usize, l19, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                } else {
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l18, l19, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l19, 1i64, host)?;
            l19 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_80f720b2ef63(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_80f720b2ef63_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ac3b6584517e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 33i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l13 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 34i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l14, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 35i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 24i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 1i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l17, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 11usize, l0, s_i32_1, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                }
            }
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 36i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l19, host)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l20, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
                }
            }
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, 37i32, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 1i32, s_i32_3, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 23i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l24, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l22, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l5, l7, l8, 2i32, s_i32_7, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l24, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l12, 0i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l1, l2, l3, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 23i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 5u32)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host)?;
    let __t0 = l0;
    let __t1 = 0i64;
    return dispatch.tail_step_p_i32_i64_ret_void(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_ac3b6584517e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_ac3b6584517e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cf869b9cc430(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 19i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l13, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 19i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_8 = ops::i32_load(vm, 0, l12, 8u32)?;
                    s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_8, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 20i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_0, 0i64, host)?;
                            l14 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, s_i32_1, 7i64, host)?;
                                } else {
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, s_i32_1, 7i64, host)?;
                                }
                            }
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                        } else {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 20i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 20i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_0, 0i64, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_0, 0i64, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = 1i64;
                } else {
                    s_i64_0 = 2i64;
                }
            }
            l17 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l13, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                } else {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l16, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, l17, host)?;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l13, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 1i64, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_c058a1f5f958_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i32_12: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_ne(l12, 0i32), host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_5 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, l5, l6, l12, s_i32_5, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l18 = s_i32_0;
            l19 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l19, l18) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                    l20 = s_i32_0;
                    'blk_7: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 0u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, s_i32_1, s_i64_2, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 8u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, s_i32_1, s_i64_2, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                    }
                    l19 = ops::i32_add(l19, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 4i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l21 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 0u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, s_i32_1, s_i64_2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 8u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, s_i32_1, s_i64_2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 5i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 9usize, l0, s_i32_1, ops::i64_extend_i32_u(l12), host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 6i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            l22 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l25, l24) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host)?;
                    }
                    l25 = ops::i32_add(l25, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 7i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l27 = 0i64;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    'blk_17: {
                        if ops::i64_gt_u(l27, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                        } else {
                        }
                    }
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, l27, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, ops::i64_extend_i32_u(l12), host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, ops::i64_extend_i32_u(l12), host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 1i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    vm.deduct_1(host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_22: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 12i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_24: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                }
            }
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_3, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 17i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            l29 = ops::i32_ne(l12, 0i32);
            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l0, l31, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, s_i32_0, 0i64, host)?;
    l32 = s_i32_0;
    s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_12 = ops::i32_load(vm, 0, l32, 12u32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l2;
    let __t3 = s_i32_3;
    let __t4 = s_i32_4;
    let __t5 = l4;
    let __t6 = l5;
    let __t7 = l6;
    let __t8 = l7;
    let __t9 = l8;
    let __t10 = l9;
    let __t11 = l32;
    let __t12 = s_i32_12;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(c_map, 20usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10, __t11, __t12);
    }

    #[inline(never)]
    pub fn f_c058a1f5f958(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_c058a1f5f958_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2b34e3d574c8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ge_u(l10, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l10, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 7i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    l14 = 1i32;
                    return Ok(l14);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, 8i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589980711i64;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i64_0 = 8589980712i64;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    'blk_7: {
                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                            s_i64_0 = 8589980713i64;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                            'blk_8: {
                                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                                    s_i64_0 = 8589980727i64;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                                    'blk_9: {
                                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                                            s_i64_0 = 8589980728i64;
                                                        } else {
                                                            s_i64_0 = 8589980729i64;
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
                    l15 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, l15, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
                    l16 = 1i32;
                    return Ok(l16);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589980765i64;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i64_0 = 8589980766i64;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_12: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i64_0 = 8589980768i64;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                            s_i64_0 = 8589980776i64;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                            'blk_14: {
                                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                                    s_i64_0 = 8589980777i64;
                                                } else {
                                                    s_i64_0 = 8589980778i64;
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
            l17 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, l17, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            l18 = 1i32;
            return Ok(l18);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_eq(l10, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l10, s_i32_1);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 7i32, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    l19 = 1i32;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_18: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = 8589980784i64;
                } else {
                    s_i64_0 = 8589980785i64;
                }
            }
            l20 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, l20, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            l21 = 1i32;
            return Ok(l21);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_19: {
        if ops::i32_ge_u(l10, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l10, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, 7i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    l22 = 1i32;
                    vm.deduct_1(host)?;
                    return Ok(l22);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, s_i32_1, host)?;
            l23 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, 8i32, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, 8589980707i64, l23, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
                    l24 = 1i32;
                    vm.deduct_1(host)?;
                    return Ok(l24);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, 9i32, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, 8589980761i64, l23, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
                    l25 = 1i32;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, 10i32, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, 8589982113i64, l23, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, 8589982177i64, l23, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            l27 = 1i32;
            return Ok(l27);
        } else {
        }
    }
    l28 = 0i32;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_d03be4c89302_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_6 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_6, host)?;
            s_i32_0 = l0;
            s_i32_1 = l6;
            s_i32_2 = l4;
            s_i32_3 = l5;
            s_i32_4 = 1i32;
            'blk_2: {
                if ops::i32_eq(l10, s_i32_6) != 0 {
                    s_i64_5 = 8589980731i64;
                } else {
                    s_i64_5 = 8589980732i64;
                }
            }
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_6 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_6, host)?;
            s_i32_0 = l0;
            s_i32_1 = l6;
            s_i32_2 = l4;
            s_i32_3 = l5;
            s_i32_4 = 2i32;
            'blk_4: {
                if ops::i32_eq(l10, s_i32_6) != 0 {
                    s_i64_5 = 8589980782i64;
                } else {
                    s_i64_5 = 8589980783i64;
                }
            }
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l12, l13, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l11, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 13usize, l0, s_i32_1, ops::i64_extend_i32_u(s_i32_2), host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 14usize, l0, l11, 0i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 15usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 1i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host)?;
    s_i32_0 = l0;
    'blk_5: {
        if ops::i32_eq(l10, s_i32_2) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l16, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 13usize, l0, s_i32_1, 0i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d03be4c89302(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_d03be4c89302_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_214ea15aebab_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l13: i32 = p13;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, 0i64, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
    l16 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 11i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l15, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l16, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 2i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
            l17 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l10, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l17, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l15, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l16, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l17, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l15, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l16, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 1i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, 0i32, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, s_i32_1, 2i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, s_i32_1, host)?;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_214ea15aebab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_214ea15aebab_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

}
