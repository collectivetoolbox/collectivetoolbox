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

//! Generated native Rust WebAssembly substitute chunk `85900_46192_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_b7e2c2800c96(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                    l6 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store8(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    l8 = l7;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l8);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store8(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    l12 = l11;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_d563213a40dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l4 = 1i32;
                    l5 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store8(vm, 0, l6, 0u32, l4)?;
                    ops::i64_store(vm, 0, l6, 8u32, l5)?;
                    l7 = l6;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l7);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_6a65d753af9f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 32i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 9i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 13i32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 10i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                } else {
                    break 'blk_1;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, l2)) != 0 {
                break 'blk_7;
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 32i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 9i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 13i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 10i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                    l3 = s_i64_0;
                } else {
                    break 'blk_7;
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l2, l3, host)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_d18356610c1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, 32i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, 9i32, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, 13i32, host)?;
                                'blk_6: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, 10i32, host)?;
                                    }
                                }
                            }
                        }
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_b9bbd3387bcd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l2 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l2, 16u32, 48i32)?;
            l3 = l2;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 20i64, host)?;
    l4 = s_i32_0;
    l5 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l5, 0i64)) != 0 {
                break 'blk_2;
            }
            s_i64_2 = ops::i64_rem_u(l5, 10i64)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_2, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, 48i32, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
            s_i64_0 = ops::i64_div_u(l5, 10i64)?;
            l5 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l7, 0i64)) != 0 {
                break 'blk_4;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l4, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_a0617c51bac9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 58i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l5)?;
    ops::i32_store(vm, 0, l9, 20u32, l7)?;
    ops::i32_store(vm, 0, l9, 24u32, l8)?;
    l10 = l9;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l4;
    let __t1 = l10;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a0617c51bac9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a0617c51bac9_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f69225504120(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 128i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(l5, 255i32), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 194i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l6 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l7 = s_i32_0;
                            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                            l8 = l7;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                            l9 = s_i32_0;
                            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
                            ops::i32_store(vm, 0, l9, 4u32, l8)?;
                            l10 = l9;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l10);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 224i32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                    'blk_6: {
                                        if ops::i64_ge_u(s_i64_0, l2) != 0 {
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
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l15);
                                        } else {
                                        }
                                    }
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l16, 192i32), 255i32), 128i32, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            l17 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                            l18 = s_i32_0;
                                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                            l19 = l18;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                            l20 = s_i32_0;
                                            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                                            ops::i32_store(vm, 0, l20, 4u32, l19)?;
                                            l21 = l20;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l21);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l5, 31i32), 255i32), 255i32), 6i32, host)?;
                                    l22 = ops::i32_or(s_i32_0, ops::i32_and(ops::i32_and(ops::i32_and(l16, 63i32), 255i32), 255i32));
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 2i64, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 240i32, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 2i64, host)?;
                                            'blk_9: {
                                                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                                                    l23 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l24 = s_i32_0;
                                                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                                                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                                                    l25 = l24;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                    l26 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l26, 0u32, l23)?;
                                                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                                    l27 = l26;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l27);
                                                } else {
                                                }
                                            }
                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                            l28 = s_i32_0;
                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 2i64, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                            l29 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l28, 192i32), 255i32), 128i32, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l29, 192i32), 255i32), 128i32, host)?;
                                                }
                                            }
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l30 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l31 = s_i32_0;
                                                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                                                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                                                    l32 = l31;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                    l33 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                                                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                                    l34 = l33;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l34);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l5, 15i32), 255i32), 255i32), 12i32, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l28, 63i32), 255i32), 255i32), 6i32, host)?;
                                            l35 = ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, ops::i32_and(ops::i32_and(ops::i32_and(l29, 63i32), 255i32), 255i32)));
                                            'blk_12: {
                                                if ops::i32_lt_u(l35, 2048i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_13: {
                                                        if ops::i32_ge_u(l35, 55296i32) != 0 {
                                                            s_i32_0 = ops::i32_le_u(l35, 57343i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l36 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l37 = s_i32_0;
                                                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                                                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                                                    l38 = l37;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                    l39 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l39, 0u32, l36)?;
                                                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                                    l40 = l39;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l40);
                                                } else {
                                                }
                                            }
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l35, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 3i64, host)?;
                                            l4 = s_i64_0;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 245i32, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 3i64, host)?;
                                                    'blk_16: {
                                                        if ops::i64_ge_u(s_i64_0, l2) != 0 {
                                                            l41 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l42 = s_i32_0;
                                                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                                            l43 = l42;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l44 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                                                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                                            l45 = l44;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            return Ok(l45);
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 1i64, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                    l46 = s_i32_0;
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 2i64, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                    l47 = s_i32_0;
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 3i64, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                    l48 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l46, 192i32), 255i32), 128i32, host)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l47, 192i32), 255i32), 128i32, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, ops::i32_and(ops::i32_and(l48, 192i32), 255i32), 128i32, host)?;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            l49 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                            l51 = l50;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l52 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l52, 0u32, l49)?;
                                                            ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                                            l53 = l52;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            return Ok(l53);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l5, 7i32), 255i32), 255i32), 18i32, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l46, 63i32), 255i32), 255i32), 12i32, host)?;
                                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(ops::i32_and(l47, 63i32), 255i32), 255i32), 6i32, host)?;
                                                    l54 = ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, ops::i32_or(s_i32_2, ops::i32_and(ops::i32_and(ops::i32_and(l48, 63i32), 255i32), 255i32))));
                                                    'blk_20: {
                                                        if ops::i32_lt_u(l54, 65536i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_gt_u(l54, 1114111i32);
                                                        }
                                                    }
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l55 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l56 = s_i32_0;
                                                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                                            l57 = l56;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l58 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                                                            ops::i32_store(vm, 0, l58, 4u32, l57)?;
                                                            l59 = l58;
                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                            return Ok(l59);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l54, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l4, 4i64, host)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                    l60 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                    l61 = s_i32_0;
                                                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                                                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                                                    l62 = l61;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                    l63 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                                                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                                    l64 = l63;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l64);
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
    l65 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    l67 = s_i32_0;
    ops::i32_store8(vm, 0, l67, 0u32, l65)?;
    ops::i32_store(vm, 0, l67, 4u32, l66)?;
    l68 = l67;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_6fda9f90b21b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
        }
    }
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l5)?;
            ops::i32_store(vm, 0, l8, 20u32, l6)?;
            ops::i32_store(vm, 0, l8, 24u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l19 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, l3, host)?;
    l20 = l18;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l24, host)?;
                l25 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                'blk_7: {
                    if ops::i32_eq(l25, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                        'blk_8: {
                            if ops::i32_eq(l25, s_i32_1) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                s_i32_0 = ops::i32_eq(l25, s_i32_1);
                            }
                        }
                    }
                }
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, l24, host)?;
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, s_i32_1, host)?;
    l26 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l19, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l28 = s_i32_0;
    ops::i32_store8(vm, 0, l28, 0u32, l26)?;
    ops::i32_store(vm, 0, l28, 4u32, l27)?;
    l29 = l28;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_37c1100a282f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l4);
        } else {
        }
    }
    l5 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l6 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l6);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l7 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_d15c64bac7a0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 2334106421097295433i64)?;
    l10 = l9;
    l11 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l12, 16u32, 7379557481919572256i64)?;
    ops::i32_store8(vm, 0, l12, 24u32, 105i32)?;
    ops::i32_store8(vm, 0, l12, 25u32, 101i32)?;
    ops::i32_store8(vm, 0, l12, 26u32, 114i32)?;
    ops::i32_store8(vm, 0, l12, 27u32, 32i32)?;
    ops::i32_store8(vm, 0, l12, 28u32, 39i32)?;
    l13 = l12;
    l14 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l15, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l15, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l15, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l15, 20u32, 32i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1, l2, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l18, 16u32, l10)?;
    ops::i32_store(vm, 0, l18, 20u32, l11)?;
    ops::i32_store(vm, 0, l18, 24u32, l13)?;
    ops::i32_store(vm, 0, l18, 28u32, l14)?;
    ops::i32_store(vm, 0, l18, 32u32, l16)?;
    ops::i32_store(vm, 0, l18, 36u32, l17)?;
    l19 = l18;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    let __t0 = l8;
    let __t1 = l19;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d15c64bac7a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d15c64bac7a0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_22287f9dc296_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7955940194784998722i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 7307970440389555232i64)?;
            ops::i32_store8(vm, 0, l9, 32u32, 121i32)?;
            ops::i32_store8(vm, 0, l9, 33u32, 119i32)?;
            ops::i32_store8(vm, 0, l9, 34u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 35u32, 114i32)?;
            ops::i32_store8(vm, 0, l9, 36u32, 100i32)?;
            ops::i32_store8(vm, 0, l9, 37u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 38u32, 39i32)?;
            l10 = l9;
            l11 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8390046051173867559i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 7234315323332452896i64)?;
            ops::i32_store8(vm, 0, l12, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l12, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 34u32, 115i32)?;
            ops::i32_store8(vm, 0, l12, 35u32, 32i32)?;
            l13 = l12;
            l14 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7379557481919572256i64)?;
            ops::i32_store8(vm, 0, l15, 24u32, 105i32)?;
            ops::i32_store8(vm, 0, l15, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l15, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l15, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l15, 28u32, 97i32)?;
            ops::i32_store8(vm, 0, l15, 29u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 30u32, 32i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l10)?;
            ops::i32_store(vm, 0, l18, 20u32, l11)?;
            ops::i32_store(vm, 0, l18, 24u32, l13)?;
            ops::i32_store(vm, 0, l18, 28u32, l14)?;
            ops::i32_store(vm, 0, l18, 32u32, l16)?;
            ops::i32_store(vm, 0, l18, 36u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t0 = l8;
            let __t1 = l19;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
    }

    #[inline(never)]
    pub fn f_22287f9dc296(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_22287f9dc296_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c4ecf63d8229_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l5 = s_i32_3;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l5, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l5, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l5, 22u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    'blk_2: {
        if l3 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7955940194784998722i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 7237970110066289440i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 7093843921086869280i64)?;
            ops::i32_store8(vm, 0, l12, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l12, 41u32, 39i32)?;
            l13 = l12;
            l14 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 8390046051173867559i64)?;
            ops::i64_store(vm, 0, l15, 24u32, 7234315323332452896i64)?;
            ops::i64_store(vm, 0, l15, 32u32, 8391736016636174624i64)?;
            ops::i64_store(vm, 0, l15, 40u32, 7954874719497711209i64)?;
            ops::i64_store(vm, 0, l15, 48u32, 6998719600819333492i64)?;
            ops::i32_store8(vm, 0, l15, 56u32, 116i32)?;
            ops::i32_store8(vm, 0, l15, 57u32, 32i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l13)?;
            ops::i32_store(vm, 0, l18, 20u32, l14)?;
            ops::i32_store(vm, 0, l18, 24u32, l16)?;
            ops::i32_store(vm, 0, l18, 28u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t0 = l11;
            let __t1 = l19;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
    }

    #[inline(never)]
    pub fn f_c4ecf63d8229(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c4ecf63d8229_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ce748aeeb3ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 10i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l11 = 0i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    l14 = l13;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l14);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l7, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l16 = 0i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, 48i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l21 = 0i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l24);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l8 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l25 = 1i32;
    l26 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l25)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    l28 = l27;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_58b8cdf7c097(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 38i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 22i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 22i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
    ops::i64_store(vm, 0, l5, 24u32, 8390891550143439684i64)?;
    ops::i32_store8(vm, 0, l5, 32u32, 104i32)?;
    ops::i32_store8(vm, 0, l5, 33u32, 97i32)?;
    ops::i32_store8(vm, 0, l5, 34u32, 110i32)?;
    ops::i32_store8(vm, 0, l5, 35u32, 100i32)?;
    ops::i32_store8(vm, 0, l5, 36u32, 32i32)?;
    ops::i32_store8(vm, 0, l5, 37u32, 39i32)?;
    l6 = l5;
    l7 = l0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 39i32)?;
    l9 = l8;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l6)?;
    ops::i32_store(vm, 0, l10, 20u32, l7)?;
    ops::i32_store(vm, 0, l10, 24u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l12, 0i64) != 0 {
            l13 = 0i32;
            l14 = l2;
            l15 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l3, 0i64, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, 117i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l3, 1i64, l12, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l20 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_eq(l20, 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i64_gt_u(l20, 8i64);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l21 = 0i32;
                    l22 = l2;
                    l23 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l25);
                } else {
                }
            }
            l26 = 0i64;
            l27 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, l20)) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l19, l27, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l28, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 16i64, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l28, 48i32, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, ops::i64_extend_i32_u(ops::i32_and(s_i32_1, 255i32)), host)?;
                            l26 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l28, 97i32, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l28, 102i32, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 16i64, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l28, 97i32, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_1, 10i32, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, ops::i64_extend_i32_u(ops::i32_and(s_i32_1, 255i32)), host)?;
                                    l26 = s_i64_0;
                                } else {
                                    l29 = 0i32;
                                    l30 = l2;
                                    l31 = l11;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l32, 4u32, l30)?;
                                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                                    l33 = l32;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l33);
                                }
                            }
                        }
                    }
                    'blk_10: {
                        if ops::i64_gt_u(l26, 1114111i64) != 0 {
                            l34 = 0i32;
                            l35 = l2;
                            l36 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l35)?;
                            ops::i32_store(vm, 0, l37, 8u32, l36)?;
                            l38 = l37;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l38);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l39 = 1i32;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l39)?;
            ops::i32_store(vm, 0, l43, 4u32, l40)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l44);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, 102i32, host)?;
    vm.deduct_1(host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l3, 1i64, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l46 = 0i32;
                    l47 = l2;
                    l48 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l50);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                    s_i32_0 = ops::i32_gt_u(s_i32_0, 1114111i32);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l52 = 0i32;
                    l53 = l2;
                    l54 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store8(vm, 0, l55, 0u32, l52)?;
                    ops::i32_store(vm, 0, l55, 4u32, l53)?;
                    ops::i32_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l56);
                } else {
                }
            }
            l57 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l57)?;
            ops::i32_store(vm, 0, l61, 4u32, l58)?;
            ops::i32_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, 108i32, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l3, 1i64, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l64 = 0i32;
                    l65 = l2;
                    l66 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l64)?;
                    ops::i32_store(vm, 0, l67, 4u32, l65)?;
                    ops::i32_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l68);
                } else {
                }
            }
            l69 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, s_i32_0, host)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l69)?;
            ops::i32_store(vm, 0, l73, 4u32, l70)?;
            ops::i32_store(vm, 0, l73, 8u32, l72)?;
            l74 = l73;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l74);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l3, host)?;
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l76 = 0i32;
            l77 = l2;
            l78 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l76)?;
            ops::i32_store(vm, 0, l79, 4u32, l77)?;
            ops::i32_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
    l81 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
    'blk_18: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
            s_i32_0 = ops::i32_gt_u(s_i32_0, 1114111i32);
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l82 = 0i32;
            l83 = l2;
            l84 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l82)?;
            ops::i32_store(vm, 0, l85, 4u32, l83)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l86);
        } else {
        }
    }
    l87 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, s_i32_0, host)?;
    l88 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
    l90 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l91 = s_i32_0;
    ops::i32_store8(vm, 0, l91, 0u32, l87)?;
    ops::i32_store(vm, 0, l91, 4u32, l88)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_33ae00f50df1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    l2 = ops::i32_eq(s_i32_0, s_i32_1);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_7fea24a5c57f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 1u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, 45i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                if ops::i32_eqz(l1) != 0 {
                    l11 = 0i32;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l15, 1u32, l12)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    l16 = l15;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l16);
                } else {
                }
            }
            l17 = 1i32;
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, l3, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
            ops::i32_store8(vm, 0, l20, 1u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, 43i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l22 = 1i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, l3, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l22)?;
            ops::i32_store8(vm, 0, l25, 1u32, l23)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l26);
        } else {
        }
    }
    l27 = 1i32;
    l28 = 0i32;
    l29 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l30 = s_i32_0;
    ops::i32_store8(vm, 0, l30, 0u32, l27)?;
    ops::i32_store8(vm, 0, l30, 1u32, l28)?;
    ops::i32_store(vm, 0, l30, 4u32, l29)?;
    l31 = l30;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_d18c018c75a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 58i32, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 1u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l9)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
    l14 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, 0i64, l14, host)?;
    l15 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l14, 1i64, host)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, ops::i64_extend_i32_u(s_i32_2), host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l17 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l17)?;
            ops::i32_store8(vm, 0, l23, 1u32, l18)?;
            ops::i32_store(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l24);
        } else {
        }
    }
    l25 = 0i32;
    l26 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l27 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l28 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l29 = s_i32_1;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l29, 16u32, 117i32)?;
    ops::i32_store8(vm, 0, l29, 17u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l29, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 255i64, host)?;
            l27 = s_i32_0;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l30, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l30, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l30, 18u32, 50i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l30, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4294967295i64, host)?;
                    l27 = s_i32_0;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l31, 16u32, 117i32)?;
                    ops::i32_store8(vm, 0, l31, 17u32, 54i32)?;
                    ops::i32_store8(vm, 0, l31, 18u32, 52i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l31, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, -1i64, host)?;
                            l27 = s_i32_0;
                        } else {
                            vm.deduct_1(host)?;
                            'blk_6: {
                                if l3 != 0 {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l32 = s_i32_1;
                                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                    ops::i32_store(vm, 0, l32, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l32, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l32, 16u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l32, 17u32, 49i32)?;
                                    ops::i32_store8(vm, 0, l32, 18u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l32, 19u32, 56i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l32, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, -1i64, -1i64, host)?;
                                    l27 = s_i32_0;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                    l33 = s_i32_1;
                                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                    ops::i32_store(vm, 0, l33, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l33, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l33, 16u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l33, 17u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l33, 18u32, 50i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l33, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                            l25 = s_i32_0;
                                            l26 = 1i32;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 2147483647i64, host)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 2147483648i64, host)?;
                                            l28 = s_i32_0;
                                        } else {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                            l34 = s_i32_1;
                                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                                            ops::i32_store(vm, 0, l34, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l34, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l34, 16u32, 105i32)?;
                                            ops::i32_store8(vm, 0, l34, 17u32, 54i32)?;
                                            ops::i32_store8(vm, 0, l34, 18u32, 52i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l34, host)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                    l25 = s_i32_0;
                                                    l26 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 9223372036854775807i64, host)?;
                                                    l27 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, i64::MIN, host)?;
                                                    l28 = s_i32_0;
                                                } else {
                                                    'blk_10: {
                                                        if l3 != 0 {
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l35 = s_i32_1;
                                                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                                            ops::i32_store(vm, 0, l35, 4u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l35, 8u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                                            ops::i32_store8(vm, 0, l35, 16u32, 105i32)?;
                                                            ops::i32_store8(vm, 0, l35, 17u32, 49i32)?;
                                                            ops::i32_store8(vm, 0, l35, 18u32, 50i32)?;
                                                            ops::i32_store8(vm, 0, l35, 19u32, 56i32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l35, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_11: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                            l25 = s_i32_0;
                                                            l26 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, -1i64, 9223372036854775807i64, host)?;
                                                            l27 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, 0i64, i64::MIN, host)?;
                                                            l28 = s_i32_0;
                                                        } else {
                                                            l36 = 0i32;
                                                            l37 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l38 = s_i32_0;
                                                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                                            l39 = l38;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l40 = s_i32_0;
                                                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                                            l41 = l40;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l42 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l42, 0u32, l36)?;
                                                            ops::i32_store8(vm, 0, l42, 1u32, l37)?;
                                                            ops::i32_store(vm, 0, l42, 4u32, l39)?;
                                                            ops::i32_store(vm, 0, l42, 8u32, l41)?;
                                                            l43 = l42;
                                                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                            return Ok(l43);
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l45 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l45, 16u32, 2334106421097295433i64)?;
    l46 = l45;
    l47 = l15;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
    l48 = s_i32_1;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l48, 16u32, 7809649008907480096i64)?;
    ops::i32_store8(vm, 0, l48, 24u32, 32i32)?;
    ops::i32_store8(vm, 0, l48, 25u32, 39i32)?;
    l49 = l48;
    l50 = l0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l51, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l51, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l51, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l51, 20u32, 32i32)?;
    l52 = l51;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l1, l2, host)?;
    l53 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l54, 16u32, l46)?;
    ops::i32_store(vm, 0, l54, 20u32, l47)?;
    ops::i32_store(vm, 0, l54, 24u32, l49)?;
    ops::i32_store(vm, 0, l54, 28u32, l50)?;
    ops::i32_store(vm, 0, l54, 32u32, l52)?;
    ops::i32_store(vm, 0, l54, 36u32, l53)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l44, l54, host)?;
    l55 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l16, l26, host)?;
    l56 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l57 = 1i32;
            l58 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            l61 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l57)?;
            ops::i32_store8(vm, 0, l62, 1u32, l58)?;
            ops::i32_store(vm, 0, l62, 4u32, l60)?;
            ops::i32_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l63);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l65 = 1i32;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            l69 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l70 = s_i32_0;
            ops::i32_store8(vm, 0, l70, 0u32, l65)?;
            ops::i32_store8(vm, 0, l70, 1u32, l66)?;
            ops::i32_store(vm, 0, l70, 4u32, l68)?;
            ops::i32_store(vm, 0, l70, 8u32, l69)?;
            l71 = l70;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l71);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 1u32)?;
    l73 = s_i32_0;
    'blk_14: {
        if l73 != 0 {
            s_i32_0 = l28;
        } else {
            s_i32_0 = l27;
        }
    }
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l72, l74, host)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l75 = 1i32;
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            l79 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l75)?;
            ops::i32_store8(vm, 0, l80, 1u32, l76)?;
            ops::i32_store(vm, 0, l80, 4u32, l78)?;
            ops::i32_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l81);
        } else {
        }
    }
    'blk_16: {
        if l73 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l72, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l82 = s_i32_0;
    l83 = 1i32;
    vm.deduct_1(host)?;
    l84 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l25, l82, l72, host)?;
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
    ops::i32_store8(vm, 0, l88, 0u32, l83)?;
    ops::i32_store8(vm, 0, l88, 1u32, l84)?;
    ops::i32_store(vm, 0, l88, 4u32, l85)?;
    ops::i32_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l89);
    }

    #[inline(never)]
    pub fn f_b92be07f7359(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l9 = l8;
    l10 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    l11 = s_i32_0;
    l12 = l2;
    l13 = l3;
    l14 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l6)?;
    ops::i32_store(vm, 0, l15, 4u32, l7)?;
    ops::i32_store(vm, 0, l15, 8u32, l9)?;
    ops::i32_store8(vm, 0, l15, 12u32, l10)?;
    ops::i32_store(vm, 0, l15, 16u32, l11)?;
    ops::i64_store(vm, 0, l15, 24u32, l12)?;
    ops::i64_store(vm, 0, l15, 32u32, l13)?;
    ops::i64_store(vm, 0, l15, 40u32, l14)?;
    l16 = l15;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_c7e36477bae1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 64i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = 1i32;
            l7 = 0i32;
            l8 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 1u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l13, 0i64, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            l15 = 0i32;
            l16 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l14)?;
            ops::i32_store8(vm, 0, l19, 1u32, l15)?;
            ops::i32_store(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l13, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l22 = 0i32;
            l23 = 0i32;
            l24 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 51i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 8245924286412571680i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7377213280330279028i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 4620757157404632436i64)?;
            ops::i32_store8(vm, 0, l25, 48u32, 100i32)?;
            ops::i32_store8(vm, 0, l25, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l25, 50u32, 39i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 34i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 7598807758643225632i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 7308618095464047990i64)?;
            ops::i32_store8(vm, 0, l26, 32u32, 110i32)?;
            ops::i32_store8(vm, 0, l26, 33u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l22)?;
            ops::i32_store8(vm, 0, l28, 1u32, l23)?;
            ops::i32_store(vm, 0, l28, 4u32, l24)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l30 = 0i32;
            l31 = 0i32;
            l32 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 53i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l34, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l34, 24u32, 7021802829465543781i64)?;
            ops::i64_store(vm, 0, l34, 32u32, 2338334013408637984i64)?;
            ops::i64_store(vm, 0, l34, 40u32, 4190353653992023649i64)?;
            ops::i32_store8(vm, 0, l34, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l34, 49u32, 64i32)?;
            ops::i32_store8(vm, 0, l34, 50u32, 100i32)?;
            ops::i32_store8(vm, 0, l34, 51u32, 99i32)?;
            ops::i32_store8(vm, 0, l34, 52u32, 32i32)?;
            l35 = l34;
            l36 = l21;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l37, 16u32, 39i32)?;
            vm.deduct_1(host)?;
            l38 = l37;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 16u32, l35)?;
            ops::i32_store(vm, 0, l39, 20u32, l36)?;
            ops::i32_store(vm, 0, l39, 24u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l30)?;
            ops::i32_store8(vm, 0, l41, 1u32, l31)?;
            ops::i32_store(vm, 0, l41, 4u32, l32)?;
            ops::i32_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l21, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l44 = 0i32;
            l45 = 0i32;
            l46 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l44)?;
            ops::i32_store8(vm, 0, l48, 1u32, l45)?;
            ops::i32_store(vm, 0, l48, 4u32, l46)?;
            ops::i32_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l49);
        } else {
        }
    }
    l50 = 1i32;
    l51 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    l54 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l55 = s_i32_0;
    ops::i32_store8(vm, 0, l55, 0u32, l50)?;
    ops::i32_store8(vm, 0, l55, 1u32, l51)?;
    ops::i32_store(vm, 0, l55, 4u32, l52)?;
    ops::i32_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_8aed92d5c6f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l8 = s_i32_0;
    l9 = l1;
    l10 = l2;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l7)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
            l11 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, 1i64, host)?;
            l10 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, 34i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                    l13 = s_i32_0;
                    l14 = l9;
                    l15 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l12)?;
                    ops::i32_store(vm, 0, l18, 4u32, l13)?;
                    ops::i64_store(vm, 0, l18, 8u32, l14)?;
                    ops::i64_store(vm, 0, l18, 16u32, l15)?;
                    ops::i32_store(vm, 0, l18, 24u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, 13i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, 10i32, host)?;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    l23 = l9;
                    l24 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 37i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l26, 16u32, 7309449274987998805i64)?;
                    ops::i64_store(vm, 0, l26, 24u32, 7956009476785315940i64)?;
                    ops::i32_store8(vm, 0, l26, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l26, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l26, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l26, 35u32, 110i32)?;
                    ops::i32_store8(vm, 0, l26, 36u32, 32i32)?;
                    l27 = l26;
                    l28 = l5;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l29, 16u32, 7809649008907480096i64)?;
                    ops::i64_store(vm, 0, l29, 24u32, 7308895158390386464i64)?;
                    ops::i32_store8(vm, 0, l29, 32u32, 32i32)?;
                    l30 = l29;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                    l31 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 32i32, host)?;
                    l32 = s_i32_1;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l32, 16u32, l27)?;
                    ops::i32_store(vm, 0, l32, 20u32, l28)?;
                    ops::i32_store(vm, 0, l32, 24u32, l30)?;
                    ops::i32_store(vm, 0, l32, 28u32, l31)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, l32, host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l20)?;
                    ops::i32_store(vm, 0, l34, 4u32, l22)?;
                    ops::i64_store(vm, 0, l34, 8u32, l23)?;
                    ops::i64_store(vm, 0, l34, 16u32, l24)?;
                    ops::i32_store(vm, 0, l34, 24u32, l33)?;
                    l35 = l34;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l35);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, 47i32, host)?;
            vm.deduct_1(host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if ops::i64_ge_u(l9, l7) != 0 {
                            l36 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                            l38 = l37;
                            l39 = l9;
                            l40 = l10;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 40i32, host)?;
                            l42 = s_i32_1;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l42, 16u32, 7310575174812004948i64)?;
                            ops::i64_store(vm, 0, l42, 24u32, 8315087639676395620i64)?;
                            ops::i64_store(vm, 0, l42, 32u32, 2336920844513599843i64)?;
                            l43 = l42;
                            l44 = l5;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 25i32, host)?;
                            l45 = s_i32_1;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 9i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 9i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l45, 16u32, 7308895158390386464i64)?;
                            ops::i32_store8(vm, 0, l45, 24u32, 32i32)?;
                            l46 = l45;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                            l47 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 32i32, host)?;
                            l48 = s_i32_1;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l48, 16u32, l43)?;
                            ops::i32_store(vm, 0, l48, 20u32, l44)?;
                            ops::i32_store(vm, 0, l48, 24u32, l46)?;
                            ops::i32_store(vm, 0, l48, 28u32, l47)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l48, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l36)?;
                            ops::i32_store(vm, 0, l50, 4u32, l38)?;
                            ops::i64_store(vm, 0, l50, 8u32, l39)?;
                            ops::i64_store(vm, 0, l50, 16u32, l40)?;
                            ops::i32_store(vm, 0, l50, 24u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
                    l52 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
                    l9 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 34i32, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 34i32, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 47i32, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 47i32, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 48i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 0i32, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 97i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 7i32, host)?;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 98i32, host)?;
                                                    'blk_12: {
                                                        if s_i32_0 != 0 {
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 8i32, host)?;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 116i32, host)?;
                                                            'blk_13: {
                                                                if s_i32_0 != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 9i32, host)?;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 110i32, host)?;
                                                                    'blk_14: {
                                                                        if s_i32_0 != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 10i32, host)?;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 118i32, host)?;
                                                                            'blk_15: {
                                                                                if s_i32_0 != 0 {
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 11i32, host)?;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 102i32, host)?;
                                                                                    'blk_16: {
                                                                                        if s_i32_0 != 0 {
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 12i32, host)?;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 114i32, host)?;
                                                                                            'blk_17: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, 13i32, host)?;
                                                                                                } else {
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l52, 120i32, host)?;
                                                                                                    'blk_18: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
                                                                                                            'blk_19: {
                                                                                                                if ops::i64_ge_u(s_i64_0, l7) != 0 {
                                                                                                                    l53 = 0i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l54 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                                                                                                    l55 = l54;
                                                                                                                    l56 = l9;
                                                                                                                    l57 = l10;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l58 = s_i32_0;
                                                                                                                    vm.deduct_1(host)?;
                                                                                                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 31i32, host)?;
                                                                                                                    l59 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l59, 4u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l59, 8u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l59, 16u32, 7234316346693023813i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 24u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 25u32, 116i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 26u32, 119i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 27u32, 111i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 28u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 29u32, 104i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l59, 30u32, 101i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 31i32, host)?;
                                                                                                                    l60 = s_i32_2;
                                                                                                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l60, 4u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l60, 8u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l60, 16u32, 8319390304530866296i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 24u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 25u32, 97i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 26u32, 102i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 27u32, 116i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 28u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 29u32, 114i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l60, 30u32, 32i32)?;
                                                                                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 29i32, host)?;
                                                                                                                    l61 = s_i32_3;
                                                                                                                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l61, 4u32, 13i32)?;
                                                                                                                    ops::i32_store(vm, 0, l61, 8u32, 13i32)?;
                                                                                                                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l61, 16u32, 2336927440543690535i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l61, 24u32, 108i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l61, 25u32, 105i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l61, 26u32, 110i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l61, 27u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l61, 28u32, 32i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l60, l61, host)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l59, s_i32_2, host)?;
                                                                                                                    l62 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                                                                                                                    l63 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 24i32, host)?;
                                                                                                                    l64 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l64, 4u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l64, 8u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                                                                                                    ops::i32_store(vm, 0, l64, 16u32, l62)?;
                                                                                                                    ops::i32_store(vm, 0, l64, 20u32, l63)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l64, host)?;
                                                                                                                    l65 = s_i32_0;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                                                                                    l66 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l66, 0u32, l53)?;
                                                                                                                    ops::i32_store(vm, 0, l66, 4u32, l55)?;
                                                                                                                    ops::i64_store(vm, 0, l66, 8u32, l56)?;
                                                                                                                    ops::i64_store(vm, 0, l66, 16u32, l57)?;
                                                                                                                    ops::i32_store(vm, 0, l66, 24u32, l65)?;
                                                                                                                    l67 = l66;
                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                                                                                                    return Ok(l67);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                                                                            l68 = s_i32_0;
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                                                                            l69 = s_i32_0;
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 2i64, host)?;
                                                                                                            l9 = s_i64_0;
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, 2i64, host)?;
                                                                                                            l10 = s_i64_0;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                                                                                                            'blk_20: {
                                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                    s_i32_0 = 1i32;
                                                                                                                } else {
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 0u32)?;
                                                                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_21: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l70 = 0i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    vm.deduct_1(host)?;
                                                                                                                    l71 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                                                                                    l72 = l71;
                                                                                                                    l73 = l9;
                                                                                                                    l74 = l10;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l75 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 31i32, host)?;
                                                                                                                    l76 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l76, 4u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l76, 8u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l76, 16u32, 2334106421097295433i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 24u32, 104i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 25u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 26u32, 120i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 27u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 28u32, 100i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 29u32, 105i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l76, 30u32, 103i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 30i32, host)?;
                                                                                                                    l77 = s_i32_2;
                                                                                                                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l77, 4u32, 14i32)?;
                                                                                                                    ops::i32_store(vm, 0, l77, 8u32, 14i32)?;
                                                                                                                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l77, 16u32, 3397720102456554601i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 24u32, 120i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 25u32, 39i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 26u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 27u32, 111i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 28u32, 110i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l77, 29u32, 32i32)?;
                                                                                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 21i32, host)?;
                                                                                                                    l78 = s_i32_3;
                                                                                                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l78, 4u32, 5i32)?;
                                                                                                                    ops::i32_store(vm, 0, l78, 8u32, 5i32)?;
                                                                                                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l78, 16u32, 108i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l78, 17u32, 105i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l78, 18u32, 110i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l78, 19u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l78, 20u32, 32i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l77, l78, host)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l76, s_i32_2, host)?;
                                                                                                                    l79 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                                                                                                                    l80 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 24i32, host)?;
                                                                                                                    l81 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l81, 4u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l81, 8u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                                                                                                    ops::i32_store(vm, 0, l81, 16u32, l79)?;
                                                                                                                    ops::i32_store(vm, 0, l81, 20u32, l80)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l75, l81, host)?;
                                                                                                                    l82 = s_i32_0;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                                                                                    l83 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l83, 0u32, l70)?;
                                                                                                                    ops::i32_store(vm, 0, l83, 4u32, l72)?;
                                                                                                                    ops::i64_store(vm, 0, l83, 8u32, l73)?;
                                                                                                                    ops::i64_store(vm, 0, l83, 16u32, l74)?;
                                                                                                                    ops::i32_store(vm, 0, l83, 24u32, l82)?;
                                                                                                                    l84 = l83;
                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                                                                                                    return Ok(l84);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_1 = ops::i32_load8_u(vm, 0, l68, 1u32)?;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, 4i32, host)?;
                                                                                                            s_i32_2 = ops::i32_load8_u(vm, 0, l69, 1u32)?;
                                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, ops::i32_and(ops::i32_or(s_i32_1, s_i32_2), 255i32), host)?;
                                                                                                        } else {
                                                                                                            l85 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                            l86 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                                                                                            l87 = l86;
                                                                                                            l88 = l9;
                                                                                                            l89 = l10;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                            l90 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                                                                                                            l91 = s_i32_1;
                                                                                                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l91, 4u32, 17i32)?;
                                                                                                            ops::i32_store(vm, 0, l91, 8u32, 17i32)?;
                                                                                                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                                                                                            ops::i64_store(vm, 0, l91, 16u32, 2334106421097295433i64)?;
                                                                                                            ops::i64_store(vm, 0, l91, 24u32, 2819364900078580581i64)?;
                                                                                                            ops::i32_store8(vm, 0, l91, 32u32, 47i32)?;
                                                                                                            l92 = l91;
                                                                                                            l93 = l52;
                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 17i32, host)?;
                                                                                                            l94 = s_i32_1;
                                                                                                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l94, 4u32, 1i32)?;
                                                                                                            ops::i32_store(vm, 0, l94, 8u32, 1i32)?;
                                                                                                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                                                                                            ops::i32_store8(vm, 0, l94, 16u32, l93)?;
                                                                                                            l95 = l94;
                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 21i32, host)?;
                                                                                                            l96 = s_i32_1;
                                                                                                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l96, 4u32, 5i32)?;
                                                                                                            ops::i32_store(vm, 0, l96, 8u32, 5i32)?;
                                                                                                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 16u32, 39i32)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 17u32, 32i32)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 18u32, 105i32)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 19u32, 110i32)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 20u32, 32i32)?;
                                                                                                            l97 = l96;
                                                                                                            l98 = l5;
                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                                                                                                            l99 = s_i32_1;
                                                                                                            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l99, 4u32, 17i32)?;
                                                                                                            ops::i32_store(vm, 0, l99, 8u32, 17i32)?;
                                                                                                            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                                                                                            ops::i64_store(vm, 0, l99, 16u32, 7809649008907480096i64)?;
                                                                                                            ops::i64_store(vm, 0, l99, 24u32, 7308895158390386464i64)?;
                                                                                                            ops::i32_store8(vm, 0, l99, 32u32, 32i32)?;
                                                                                                            l100 = l99;
                                                                                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                                                                                                            l101 = s_i32_1;
                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 40i32, host)?;
                                                                                                            l102 = s_i32_1;
                                                                                                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l102, 4u32, 6i32)?;
                                                                                                            ops::i32_store(vm, 0, l102, 8u32, 6i32)?;
                                                                                                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                                                                                            ops::i32_store(vm, 0, l102, 16u32, l92)?;
                                                                                                            ops::i32_store(vm, 0, l102, 20u32, l95)?;
                                                                                                            ops::i32_store(vm, 0, l102, 24u32, l97)?;
                                                                                                            ops::i32_store(vm, 0, l102, 28u32, l98)?;
                                                                                                            ops::i32_store(vm, 0, l102, 32u32, l100)?;
                                                                                                            ops::i32_store(vm, 0, l102, 36u32, l101)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l90, l102, host)?;
                                                                                                            l103 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                                                                            l104 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l104, 0u32, l85)?;
                                                                                                            ops::i32_store(vm, 0, l104, 4u32, l87)?;
                                                                                                            ops::i64_store(vm, 0, l104, 8u32, l88)?;
                                                                                                            ops::i64_store(vm, 0, l104, 16u32, l89)?;
                                                                                                            ops::i32_store(vm, 0, l104, 24u32, l103)?;
                                                                                                            l105 = l104;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                                                                                                            return Ok(l105);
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
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 32i32, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l11, 126i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_23: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, l11, host)?;
                        } else {
                            'blk_24: {
                                if l4 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 128i32, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, l11, host)?;
                                } else {
                                    l106 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    l108 = l107;
                                    l109 = l9;
                                    l110 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l111 = s_i32_0;
                                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 43i32, host)?;
                                    l112 = s_i32_1;
                                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                    ops::i32_store(vm, 0, l112, 4u32, 27i32)?;
                                    ops::i32_store(vm, 0, l112, 8u32, 27i32)?;
                                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l112, 16u32, 8606216625675528516i64)?;
                                    ops::i64_store(vm, 0, l112, 24u32, 7070782675381937253i64)?;
                                    ops::i64_store(vm, 0, l112, 32u32, 7598538394098300025i64)?;
                                    ops::i32_store8(vm, 0, l112, 40u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l112, 41u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l112, 42u32, 32i32)?;
                                    l113 = l112;
                                    l114 = l5;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                                    l115 = s_i32_1;
                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                    ops::i32_store(vm, 0, l115, 4u32, 17i32)?;
                                    ops::i32_store(vm, 0, l115, 8u32, 17i32)?;
                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l115, 16u32, 7809649008907480096i64)?;
                                    ops::i64_store(vm, 0, l115, 24u32, 7308895158390386464i64)?;
                                    ops::i32_store8(vm, 0, l115, 32u32, 32i32)?;
                                    l116 = l115;
                                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
                                    l117 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 32i32, host)?;
                                    l118 = s_i32_1;
                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                    ops::i32_store(vm, 0, l118, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l118, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l118, 16u32, l113)?;
                                    ops::i32_store(vm, 0, l118, 20u32, l114)?;
                                    ops::i32_store(vm, 0, l118, 24u32, l116)?;
                                    ops::i32_store(vm, 0, l118, 28u32, l117)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l111, l118, host)?;
                                    l119 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store8(vm, 0, l120, 0u32, l106)?;
                                    ops::i32_store(vm, 0, l120, 4u32, l108)?;
                                    ops::i64_store(vm, 0, l120, 8u32, l109)?;
                                    ops::i64_store(vm, 0, l120, 16u32, l110)?;
                                    ops::i32_store(vm, 0, l120, 24u32, l119)?;
                                    l121 = l120;
                                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                                    return Ok(l121);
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
    l122 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    l124 = l123;
    l125 = l9;
    l126 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 25i32, host)?;
    l128 = s_i32_1;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l128, 16u32, 7234315298837589589i64)?;
    ops::i32_store8(vm, 0, l128, 24u32, 32i32)?;
    l129 = l128;
    l130 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
    l131 = s_i32_1;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 17i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l131, 16u32, 7809649008907480096i64)?;
    ops::i64_store(vm, 0, l131, 24u32, 7308895158390386464i64)?;
    ops::i32_store8(vm, 0, l131, 32u32, 32i32)?;
    l132 = l131;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l3, host)?;
    l133 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 32i32, host)?;
    l134 = s_i32_1;
    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
    ops::i32_store(vm, 0, l134, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l134, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l134, 16u32, l129)?;
    ops::i32_store(vm, 0, l134, 20u32, l130)?;
    ops::i32_store(vm, 0, l134, 24u32, l132)?;
    ops::i32_store(vm, 0, l134, 28u32, l133)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l127, l134, host)?;
    l135 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
    l136 = s_i32_0;
    ops::i32_store8(vm, 0, l136, 0u32, l122)?;
    ops::i32_store(vm, 0, l136, 4u32, l124)?;
    ops::i64_store(vm, 0, l136, 8u32, l125)?;
    ops::i64_store(vm, 0, l136, 16u32, l126)?;
    ops::i32_store(vm, 0, l136, 24u32, l135)?;
    l137 = l136;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l137);
    }

    #[inline(never)]
    pub fn f_6d95d9aace2f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 32i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 9i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 13i32, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 10i32, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 46i32, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 59i32, host)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 123i32, host)?;
                                                    'blk_7: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 125i32, host)?;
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
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_2d27bbbe5880(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = ops::i64_div_u(l2, 4i64)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_0, 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = 1i64;
    l6 = 1i64;
    l7 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if l7 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 32i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 13i32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 10i32, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 9i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
                    l9 = s_i64_0;
                    s_i64_0 = ops::i64_rem_u(l9, 4i64)?;
                    'blk_8: {
                        if ops::i64_ne(s_i64_0, 0i64) != 0 {
                            l10 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            l12 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 39i32, host)?;
                            l14 = s_i32_1;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l14, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l14, 24u32, 8386111998636879465i64)?;
                            ops::i32_store8(vm, 0, l14, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l14, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l14, 34u32, 110i32)?;
                            ops::i32_store8(vm, 0, l14, 35u32, 32i32)?;
                            ops::i32_store8(vm, 0, l14, 36u32, 97i32)?;
                            ops::i32_store8(vm, 0, l14, 37u32, 116i32)?;
                            ops::i32_store8(vm, 0, l14, 38u32, 32i32)?;
                            l15 = l14;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l6, host)?;
                            l16 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 35i32, host)?;
                            l17 = s_i32_1;
                            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                            ops::i32_store(vm, 0, l17, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l17, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l17, 16u32, 8386658464824631354i64)?;
                            ops::i64_store(vm, 0, l17, 24u32, 7815272714207257701i64)?;
                            ops::i32_store8(vm, 0, l17, 32u32, 116i32)?;
                            ops::i32_store8(vm, 0, l17, 33u32, 105i32)?;
                            ops::i32_store8(vm, 0, l17, 34u32, 112i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 35i32, host)?;
                            l18 = s_i32_2;
                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                            ops::i32_store(vm, 0, l18, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l18, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l18, 16u32, 2320515332325795180i64)?;
                            ops::i64_store(vm, 0, l18, 24u32, 2318354787485184115i64)?;
                            ops::i32_store8(vm, 0, l18, 32u32, 102i32)?;
                            ops::i32_store8(vm, 0, l18, 33u32, 111i32)?;
                            ops::i32_store8(vm, 0, l18, 34u32, 117i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 19i32, host)?;
                            l19 = s_i32_3;
                            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                            ops::i32_store(vm, 0, l19, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l19, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l19, 16u32, 110i32)?;
                            ops::i32_store8(vm, 0, l19, 17u32, 100i32)?;
                            ops::i32_store8(vm, 0, l19, 18u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l18, l19, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, s_i32_2, host)?;
                            l20 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l9, host)?;
                            l21 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 32i32, host)?;
                            l22 = s_i32_1;
                            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                            ops::i32_store(vm, 0, l22, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l22, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l22, 16u32, l15)?;
                            ops::i32_store(vm, 0, l22, 20u32, l16)?;
                            ops::i32_store(vm, 0, l22, 24u32, l20)?;
                            ops::i32_store(vm, 0, l22, 28u32, l21)?;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l13, l22, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l10)?;
                            ops::i32_store(vm, 0, l24, 4u32, l12)?;
                            ops::i32_store(vm, 0, l24, 8u32, l23)?;
                            l25 = l24;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l25);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 13i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                    'blk_10: {
                        if ops::i64_lt_u(s_i64_0, l2) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 10i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 2i64, host)?;
                            l4 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 1i64, host)?;
                    l5 = s_i64_0;
                    l6 = 1i64;
                    l7 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 10i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 1i64, host)?;
                            l5 = s_i64_0;
                            l6 = 1i64;
                            l7 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 32i32, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                    l6 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 9i32, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            l26 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l27 = s_i32_0;
                                            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                            l28 = l27;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l29 = s_i32_0;
                                            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                                            l30 = s_i32_1;
                                            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                            ops::i32_store(vm, 0, l30, 4u32, 17i32)?;
                                            ops::i32_store(vm, 0, l30, 8u32, 17i32)?;
                                            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l30, 16u32, 8241983568019087700i64)?;
                                            ops::i64_store(vm, 0, l30, 24u32, 8386019656841061217i64)?;
                                            ops::i32_store8(vm, 0, l30, 32u32, 32i32)?;
                                            l31 = l30;
                                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l6, host)?;
                                            l32 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 42i32, host)?;
                                            l33 = s_i32_1;
                                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                            ops::i32_store(vm, 0, l33, 4u32, 26i32)?;
                                            ops::i32_store(vm, 0, l33, 8u32, 26i32)?;
                                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l33, 16u32, 7022072122762815776i64)?;
                                            ops::i64_store(vm, 0, l33, 24u32, 7575164960195439724i64)?;
                                            ops::i64_store(vm, 0, l33, 32u32, 5504919787791392878i64)?;
                                            ops::i32_store8(vm, 0, l33, 40u32, 32i32)?;
                                            ops::i32_store8(vm, 0, l33, 41u32, 51i32)?;
                                            l34 = l33;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                            l35 = s_i32_1;
                                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                            ops::i32_store(vm, 0, l35, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l35, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l35, 16u32, l31)?;
                                            ops::i32_store(vm, 0, l35, 20u32, l32)?;
                                            ops::i32_store(vm, 0, l35, 24u32, l34)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l29, l35, host)?;
                                            l36 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l37 = s_i32_0;
                                            ops::i32_store8(vm, 0, l37, 0u32, l26)?;
                                            ops::i32_store(vm, 0, l37, 4u32, l28)?;
                                            ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                            l38 = l37;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l38);
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 123i32, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    l39 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                    l40 = s_i32_0;
                                                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                                    l41 = l40;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                    l42 = s_i32_0;
                                                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 37i32, host)?;
                                                    l43 = s_i32_1;
                                                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                                                    ops::i32_store(vm, 0, l43, 4u32, 21i32)?;
                                                    ops::i32_store(vm, 0, l43, 8u32, 21i32)?;
                                                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                                                    ops::i64_store(vm, 0, l43, 16u32, 2334956330917654607i64)?;
                                                    ops::i64_store(vm, 0, l43, 24u32, 8874097210587968098i64)?;
                                                    ops::i32_store8(vm, 0, l43, 32u32, 39i32)?;
                                                    ops::i32_store8(vm, 0, l43, 33u32, 32i32)?;
                                                    ops::i32_store8(vm, 0, l43, 34u32, 97i32)?;
                                                    ops::i32_store8(vm, 0, l43, 35u32, 116i32)?;
                                                    ops::i32_store8(vm, 0, l43, 36u32, 32i32)?;
                                                    l44 = l43;
                                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l6, host)?;
                                                    l45 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 42i32, host)?;
                                                    l46 = s_i32_1;
                                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                                    ops::i32_store(vm, 0, l46, 4u32, 26i32)?;
                                                    ops::i32_store(vm, 0, l46, 8u32, 26i32)?;
                                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                                    ops::i64_store(vm, 0, l46, 16u32, 7022072122762815776i64)?;
                                                    ops::i64_store(vm, 0, l46, 24u32, 7575164960195439724i64)?;
                                                    ops::i64_store(vm, 0, l46, 32u32, 5504919787791392878i64)?;
                                                    ops::i32_store8(vm, 0, l46, 40u32, 32i32)?;
                                                    ops::i32_store8(vm, 0, l46, 41u32, 51i32)?;
                                                    l47 = l46;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                    l48 = s_i32_1;
                                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                                    ops::i32_store(vm, 0, l48, 4u32, 3i32)?;
                                                    ops::i32_store(vm, 0, l48, 8u32, 3i32)?;
                                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l48, 16u32, l44)?;
                                                    ops::i32_store(vm, 0, l48, 20u32, l45)?;
                                                    ops::i32_store(vm, 0, l48, 24u32, l47)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l42, l48, host)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l50, 0u32, l39)?;
                                                    ops::i32_store(vm, 0, l50, 4u32, l41)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, l49)?;
                                                    l51 = l50;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l51);
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 46i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 59i32, host)?;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                            l52 = s_i32_2;
                                                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                                                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                                                            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                                            s_i32_1 = dispatch.call_p_i32_i32_i64_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_1, l52, l5, l6, s_i64_5, host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                            l4 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                                            l6 = s_i64_0;
                                                            l7 = 0i32;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 125i32, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                    l53 = s_i32_2;
                                                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                                                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                                                    s_i32_1 = dispatch.call_p_i32_i32_i64_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_1, l53, l5, l6, s_i64_5, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                    l4 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                                                    l6 = s_i64_0;
                                                                    l7 = 0i32;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 58i32, host)?;
                                                                    'blk_19: {
                                                                        if s_i32_0 != 0 {
                                                                            'blk_20: {
                                                                                if l7 != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                    'blk_21: {
                                                                                        if ops::i64_ge_u(s_i64_0, l2) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 32i32, host)?;
                                                                                            'blk_22: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 13i32, host)?;
                                                                                                    'blk_23: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 10i32, host)?;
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
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            l54 = l6;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                            'blk_25: {
                                                                                if ops::i64_lt_u(l4, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 32i32, host)?;
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            'blk_26: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            l55 = l4;
                                                                            'blk_27: {
                                                                                'blk_28: loop {
                                                                                    vm.deduct_1(host)?;
                                                                                    if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                                                                        break 'blk_27;
                                                                                    }
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
                                                                                    l56 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 13i32, host)?;
                                                                                    'blk_29: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 10i32, host)?;
                                                                                        }
                                                                                    }
                                                                                    'blk_30: {
                                                                                        if s_i32_0 != 0 {
                                                                                            break 'blk_27;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                    continue 'blk_28;
                                                                                    break 'blk_28;
                                                                                }
                                                                            }
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l55, l4, host)?;
                                                                            l57 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l57, host)?;
                                                                            l58 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                                                                            'blk_31: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    l59 = 0i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                    l60 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                                                                    l61 = l60;
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                                                                    l62 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                                                    l63 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l63, 0u32, l59)?;
                                                                                    ops::i32_store(vm, 0, l63, 4u32, l61)?;
                                                                                    ops::i32_store(vm, 0, l63, 8u32, l62)?;
                                                                                    l64 = l63;
                                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                    return Ok(l64);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                                            l65 = s_i32_1;
                                                                            l66 = l57;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                            l67 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                                                            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                                                            l68 = l67;
                                                                            s_i32_1 = ops::i32_load8_u(vm, 0, l58, 1u32)?;
                                                                            l69 = s_i32_1;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
                                                                            l70 = s_i32_1;
                                                                            l71 = l5;
                                                                            l72 = l54;
                                                                            l73 = l54;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 48i32, host)?;
                                                                            l74 = s_i32_1;
                                                                            ops::i32_store8(vm, 0, l74, 0u32, l65)?;
                                                                            ops::i32_store(vm, 0, l74, 4u32, l66)?;
                                                                            ops::i32_store(vm, 0, l74, 8u32, l68)?;
                                                                            ops::i32_store8(vm, 0, l74, 12u32, l69)?;
                                                                            ops::i32_store(vm, 0, l74, 16u32, l70)?;
                                                                            ops::i64_store(vm, 0, l74, 24u32, l71)?;
                                                                            ops::i64_store(vm, 0, l74, 32u32, l72)?;
                                                                            ops::i64_store(vm, 0, l74, 40u32, l73)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, l74, host)?;
                                                                            l7 = 0i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 58i32, host)?;
                                                                            'blk_32: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                    'blk_33: {
                                                                                        if ops::i64_lt_u(s_i64_0, l2) != 0 {
                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 58i32, host)?;
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            'blk_34: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                    l75 = s_i32_2;
                                                                                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                                                                                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 2i64, host)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i64_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_1, l75, l5, l6, s_i64_5, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 2i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 2i64, host)?;
                                                                                    l6 = s_i64_0;
                                                                                    l7 = 0i32;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 34i32, host)?;
                                                                                    'blk_35: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l76 = 0i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                            l77 = s_i32_0;
                                                                                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                                                                            l78 = l77;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                            l79 = s_i32_0;
                                                                                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 47i32, host)?;
                                                                                            l80 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l80, 4u32, 31i32)?;
                                                                                            ops::i32_store(vm, 0, l80, 8u32, 31i32)?;
                                                                                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                                                                            ops::i64_store(vm, 0, l80, 16u32, 8247343400600363330i64)?;
                                                                                            ops::i64_store(vm, 0, l80, 24u32, 7310584008250191465i64)?;
                                                                                            ops::i64_store(vm, 0, l80, 32u32, 3327634726116417906i64)?;
                                                                                            ops::i32_store8(vm, 0, l80, 40u32, 46i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 41u32, 34i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 42u32, 39i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 43u32, 32i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 44u32, 97i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 45u32, 116i32)?;
                                                                                            ops::i32_store8(vm, 0, l80, 46u32, 32i32)?;
                                                                                            l81 = l80;
                                                                                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l6, host)?;
                                                                                            l82 = s_i32_1;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 39i32, host)?;
                                                                                            l83 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l83, 4u32, 23i32)?;
                                                                                            ops::i32_store(vm, 0, l83, 8u32, 23i32)?;
                                                                                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                                                                                            ops::i64_store(vm, 0, l83, 16u32, 8315736661801919008i64)?;
                                                                                            ops::i64_store(vm, 0, l83, 24u32, 7449363159022793760i64)?;
                                                                                            ops::i32_store8(vm, 0, l83, 32u32, 101i32)?;
                                                                                            ops::i32_store8(vm, 0, l83, 33u32, 82i32)?;
                                                                                            ops::i32_store8(vm, 0, l83, 34u32, 32i32)?;
                                                                                            ops::i32_store8(vm, 0, l83, 35u32, 51i32)?;
                                                                                            vm.deduct_1(host)?;
                                                                                            ops::i32_store8(vm, 0, l83, 36u32, 59i32)?;
                                                                                            ops::i32_store8(vm, 0, l83, 37u32, 32i32)?;
                                                                                            ops::i32_store8(vm, 0, l83, 38u32, 117i32)?;
                                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 37i32, host)?;
                                                                                            l84 = s_i32_2;
                                                                                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l84, 4u32, 21i32)?;
                                                                                            ops::i32_store(vm, 0, l84, 8u32, 21i32)?;
                                                                                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                                                                            ops::i64_store(vm, 0, l84, 16u32, 3327647899883431283i64)?;
                                                                                            ops::i64_store(vm, 0, l84, 24u32, 7022329117733888034i64)?;
                                                                                            ops::i32_store8(vm, 0, l84, 32u32, 103i32)?;
                                                                                            ops::i32_store8(vm, 0, l84, 33u32, 101i32)?;
                                                                                            ops::i32_store8(vm, 0, l84, 34u32, 76i32)?;
                                                                                            ops::i32_store8(vm, 0, l84, 35u32, 32i32)?;
                                                                                            ops::i32_store8(vm, 0, l84, 36u32, 51i32)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l83, l84, host)?;
                                                                                            l85 = s_i32_1;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                                                            l86 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l86, 4u32, 3i32)?;
                                                                                            ops::i32_store(vm, 0, l86, 8u32, 3i32)?;
                                                                                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                                                                            ops::i32_store(vm, 0, l86, 16u32, l81)?;
                                                                                            ops::i32_store(vm, 0, l86, 20u32, l82)?;
                                                                                            ops::i32_store(vm, 0, l86, 24u32, l85)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l79, l86, host)?;
                                                                                            l87 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                                                            l88 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l88, 0u32, l76)?;
                                                                                            ops::i32_store(vm, 0, l88, 4u32, l78)?;
                                                                                            ops::i32_store(vm, 0, l88, 8u32, l87)?;
                                                                                            l89 = l88;
                                                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                            return Ok(l89);
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 98i32, host)?;
                                                                                            'blk_36: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                    'blk_37: {
                                                                                                        if ops::i64_lt_u(s_i64_0, l2) != 0 {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 34i32, host)?;
                                                                                                        } else {
                                                                                                            s_i32_0 = 0i32;
                                                                                                        }
                                                                                                    }
                                                                                                } else {
                                                                                                    s_i32_0 = 0i32;
                                                                                                }
                                                                                            }
                                                                                            'blk_38: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l90 = l6;
                                                                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 2i64, host)?;
                                                                                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 2i64, host)?;
                                                                                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 22i32, host)?;
                                                                                                    l91 = s_i32_5;
                                                                                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                                                                                    ops::i32_store(vm, 0, l91, 4u32, 6i32)?;
                                                                                                    ops::i32_store(vm, 0, l91, 8u32, 6i32)?;
                                                                                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 16u32, 98i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 17u32, 34i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 18u32, 46i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 19u32, 46i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 20u32, 46i32)?;
                                                                                                    ops::i32_store8(vm, 0, l91, 21u32, 34i32)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 15usize, l0, s_i64_1, s_i64_2, l5, 0i32, l91, host)?;
                                                                                                    l92 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                                                                                                    'blk_39: {
                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                            l93 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                            l94 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                                                                                            l95 = l94;
                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l92, 24u32)?;
                                                                                                            l96 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                                                                            l97 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l97, 0u32, l93)?;
                                                                                                            ops::i32_store(vm, 0, l97, 4u32, l95)?;
                                                                                                            ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                                                                                            l98 = l97;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                            return Ok(l98);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l92, 8u32)?;
                                                                                                    l4 = s_i64_0;
                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l92, 16u32)?;
                                                                                                    l6 = s_i64_0;
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                                                                                    s_i32_2 = ops::i32_load(vm, 0, l92, 4u32)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i64_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, l5, l90, l6, host)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                                                                                                    vm.deduct_1(host)?;
                                                                                                    l7 = 0i32;
                                                                                                } else {
                                                                                                    l99 = l6;
                                                                                                    l100 = l4;
                                                                                                    'blk_40: {
                                                                                                        'blk_41: loop {
                                                                                                            vm.deduct_1(host)?;
                                                                                                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                                                                                                break 'blk_40;
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
                                                                                                            l101 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l101, host)?;
                                                                                                            'blk_42: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    break 'blk_40;
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l101, 58i32, host)?;
                                                                                                            'blk_43: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                                    'blk_44: {
                                                                                                                        if ops::i64_lt_u(s_i64_0, l2) != 0 {
                                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 58i32, host)?;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = 0i32;
                                                                                                                        }
                                                                                                                    }
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_45: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    break 'blk_40;
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l101, 34i32, host)?;
                                                                                                            'blk_46: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l102 = 0i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l103 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                                                                                                    l104 = l103;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l105 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 30i32, host)?;
                                                                                                                    l106 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l106, 4u32, 14i32)?;
                                                                                                                    ops::i32_store(vm, 0, l106, 8u32, 14i32)?;
                                                                                                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l106, 16u32, 8386658464824651349i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 24u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 25u32, 100i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 26u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 27u32, 39i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 28u32, 34i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l106, 29u32, 39i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 31i32, host)?;
                                                                                                                    l107 = s_i32_2;
                                                                                                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l107, 4u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l107, 8u32, 15i32)?;
                                                                                                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l107, 16u32, 2334382385932429600i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 24u32, 116i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 25u32, 111i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 26u32, 107i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 27u32, 101i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 28u32, 110i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 29u32, 32i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l107, 30u32, 97i32)?;
                                                                                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 18i32, host)?;
                                                                                                                    l108 = s_i32_3;
                                                                                                                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l108, 16u32, 116i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l108, 17u32, 32i32)?;
                                                                                                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l107, l108, host)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l106, s_i32_2, host)?;
                                                                                                                    l109 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l6, host)?;
                                                                                                                    l110 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 24i32, host)?;
                                                                                                                    l111 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l111, 4u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l111, 8u32, 2i32)?;
                                                                                                                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                                                                                                    ops::i32_store(vm, 0, l111, 16u32, l109)?;
                                                                                                                    ops::i32_store(vm, 0, l111, 20u32, l110)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l105, l111, host)?;
                                                                                                                    l112 = s_i32_0;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                                                                                    l113 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l113, 0u32, l102)?;
                                                                                                                    ops::i32_store(vm, 0, l113, 4u32, l104)?;
                                                                                                                    ops::i32_store(vm, 0, l113, 8u32, l112)?;
                                                                                                                    l114 = l113;
                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                                    return Ok(l114);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l101, 128i32, host)?;
                                                                                                            'blk_47: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l115 = 0i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l116 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                                                                                                    l117 = l116;
                                                                                                                    vm.deduct_1(host)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                                                                                                    l118 = s_i32_0;
                                                                                                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 35i32, host)?;
                                                                                                                    l119 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l119, 4u32, 19i32)?;
                                                                                                                    ops::i32_store(vm, 0, l119, 8u32, 19i32)?;
                                                                                                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l119, 16u32, 5279154727608545102i64)?;
                                                                                                                    ops::i64_store(vm, 0, l119, 24u32, 2336916768757653577i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l119, 32u32, 97i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l119, 33u32, 116i32)?;
                                                                                                                    ops::i32_store8(vm, 0, l119, 34u32, 32i32)?;
                                                                                                                    l120 = l119;
                                                                                                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l5, l99, host)?;
                                                                                                                    l121 = s_i32_1;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 33i32, host)?;
                                                                                                                    l122 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l122, 4u32, 17i32)?;
                                                                                                                    ops::i32_store(vm, 0, l122, 8u32, 17i32)?;
                                                                                                                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                                                                                                                    ops::i64_store(vm, 0, l122, 16u32, 7306080440097795872i64)?;
                                                                                                                    ops::i64_store(vm, 0, l122, 24u32, 8389754676499669792i64)?;
                                                                                                                    ops::i32_store8(vm, 0, l122, 32u32, 115i32)?;
                                                                                                                    l123 = l122;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 28i32, host)?;
                                                                                                                    l124 = s_i32_1;
                                                                                                                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l124, 4u32, 3i32)?;
                                                                                                                    ops::i32_store(vm, 0, l124, 8u32, 3i32)?;
                                                                                                                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                                                                                                    ops::i32_store(vm, 0, l124, 16u32, l120)?;
                                                                                                                    ops::i32_store(vm, 0, l124, 20u32, l121)?;
                                                                                                                    ops::i32_store(vm, 0, l124, 24u32, l123)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l118, l124, host)?;
                                                                                                                    l125 = s_i32_0;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                                                                                                    l126 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l126, 0u32, l115)?;
                                                                                                                    ops::i32_store(vm, 0, l126, 4u32, l117)?;
                                                                                                                    ops::i32_store(vm, 0, l126, 8u32, l125)?;
                                                                                                                    l127 = l126;
                                                                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                                    return Ok(l127);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                                                                                                            l4 = s_i64_0;
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
                                                                                                            l6 = s_i64_0;
                                                                                                            continue 'blk_41;
                                                                                                            break 'blk_41;
                                                                                                        }
                                                                                                    }
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                                                                    s_i32_2 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l100, l4, host)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i64_i64_i64_ret_i32(vm, c_map, 11usize, s_i32_1, s_i32_2, l5, l99, l6, host)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
                                                                                                    l7 = 0i32;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l128 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l3, host)?;
    l129 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
    l132 = s_i32_0;
    ops::i32_store8(vm, 0, l132, 0u32, l128)?;
    ops::i32_store(vm, 0, l132, 4u32, l129)?;
    ops::i32_store(vm, 0, l132, 8u32, l131)?;
    l133 = l132;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l133);
    }

    #[inline(never)]
    pub fn f_0bf0e4d4516a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 7020584575133838661i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334381252011058541i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 2338600898331435376i64)?;
            l9 = l8;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
            l10 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l9)?;
            ops::i32_store(vm, 0, l11, 20u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l4)?;
            ops::i32_store(vm, 0, l13, 4u32, l6)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l0, host)?;
    l16 = s_i32_0;
    l17 = l16;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, 58i32, host)?;
                l22 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, 92i32, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                'blk_5: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                            }
                        }
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l24 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l25 = s_i32_0;
                        ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                        ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                        l26 = l25;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                        ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                        l28 = s_i32_1;
                        ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                        ops::i32_store(vm, 0, l28, 4u32, 32i32)?;
                        ops::i32_store(vm, 0, l28, 8u32, 32i32)?;
                        ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                        ops::i64_store(vm, 0, l28, 16u32, 2334106421097295433i64)?;
                        ops::i64_store(vm, 0, l28, 24u32, 7161128523421016430i64)?;
                        ops::i64_store(vm, 0, l28, 32u32, 8295745362676686949i64)?;
                        ops::i64_store(vm, 0, l28, 40u32, 2819381384230823781i64)?;
                        l29 = l28;
                        l30 = l21;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                        l31 = s_i32_1;
                        ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                        ops::i32_store(vm, 0, l31, 4u32, 6i32)?;
                        ops::i32_store(vm, 0, l31, 8u32, 6i32)?;
                        ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                        ops::i32_store8(vm, 0, l31, 16u32, 39i32)?;
                        ops::i32_store8(vm, 0, l31, 17u32, 32i32)?;
                        ops::i32_store8(vm, 0, l31, 18u32, 105i32)?;
                        ops::i32_store8(vm, 0, l31, 19u32, 110i32)?;
                        ops::i32_store8(vm, 0, l31, 20u32, 32i32)?;
                        ops::i32_store8(vm, 0, l31, 21u32, 39i32)?;
                        l32 = l31;
                        l33 = l0;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
                        l34 = s_i32_1;
                        ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                        ops::i32_store(vm, 0, l34, 4u32, 5i32)?;
                        ops::i32_store(vm, 0, l34, 8u32, 5i32)?;
                        ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                        ops::i32_store8(vm, 0, l34, 16u32, 39i32)?;
                        ops::i32_store8(vm, 0, l34, 17u32, 32i32)?;
                        ops::i32_store8(vm, 0, l34, 18u32, 97i32)?;
                        ops::i32_store8(vm, 0, l34, 19u32, 116i32)?;
                        ops::i32_store8(vm, 0, l34, 20u32, 32i32)?;
                        l35 = l34;
                        s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
                        l36 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                        l37 = s_i32_1;
                        ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                        ops::i32_store(vm, 0, l37, 4u32, 6i32)?;
                        ops::i32_store(vm, 0, l37, 8u32, 6i32)?;
                        ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l37, 16u32, l29)?;
                        ops::i32_store(vm, 0, l37, 20u32, l30)?;
                        ops::i32_store(vm, 0, l37, 24u32, l32)?;
                        ops::i32_store(vm, 0, l37, 28u32, l33)?;
                        ops::i32_store(vm, 0, l37, 32u32, l35)?;
                        ops::i32_store(vm, 0, l37, 36u32, l36)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l27, l37, host)?;
                        l38 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store8(vm, 0, l39, 0u32, l24)?;
                        ops::i32_store(vm, 0, l39, 4u32, l26)?;
                        ops::i32_store(vm, 0, l39, 8u32, l38)?;
                        l40 = l39;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l40);
                    } else {
                    }
                }
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                l41 = s_i32_1;
                ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                vm.deduct_1(host)?;
                ops::i32_store8(vm, 0, l41, 16u32, 46i32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l41, host)?;
                'blk_8: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                        l42 = s_i32_1;
                        ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                        ops::i32_store(vm, 0, l42, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l42, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                        ops::i32_store8(vm, 0, l42, 16u32, 46i32)?;
                        ops::i32_store8(vm, 0, l42, 17u32, 46i32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l42, host)?;
                    }
                }
                'blk_9: {
                    if s_i32_0 != 0 {
                        l43 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l44 = s_i32_0;
                        ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                        ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                        l45 = l44;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l46 = s_i32_0;
                        ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                        ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                        l47 = s_i32_1;
                        ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                        ops::i32_store(vm, 0, l47, 4u32, 18i32)?;
                        ops::i32_store(vm, 0, l47, 8u32, 18i32)?;
                        ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                        ops::i64_store(vm, 0, l47, 16u32, 7311146993654195538i64)?;
                        ops::i64_store(vm, 0, l47, 24u32, 8389754676398355232i64)?;
                        ops::i32_store8(vm, 0, l47, 32u32, 32i32)?;
                        ops::i32_store8(vm, 0, l47, 33u32, 39i32)?;
                        l48 = l47;
                        l49 = l21;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                        l50 = s_i32_1;
                        ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                        ops::i32_store(vm, 0, l50, 4u32, 35i32)?;
                        ops::i32_store(vm, 0, l50, 8u32, 35i32)?;
                        ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                        ops::i64_store(vm, 0, l50, 16u32, 8316288277454331943i64)?;
                        ops::i64_store(vm, 0, l50, 24u32, 2334102070529649761i64)?;
                        ops::i64_store(vm, 0, l50, 32u32, 8315172552236363369i64)?;
                        ops::i64_store(vm, 0, l50, 40u32, 8386107265582850416i64)?;
                        ops::i32_store8(vm, 0, l50, 48u32, 104i32)?;
                        ops::i32_store8(vm, 0, l50, 49u32, 32i32)?;
                        ops::i32_store8(vm, 0, l50, 50u32, 39i32)?;
                        l51 = l50;
                        l52 = l0;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
                        l53 = s_i32_1;
                        ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                        ops::i32_store(vm, 0, l53, 4u32, 5i32)?;
                        ops::i32_store(vm, 0, l53, 8u32, 5i32)?;
                        ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                        ops::i32_store8(vm, 0, l53, 16u32, 39i32)?;
                        ops::i32_store8(vm, 0, l53, 17u32, 32i32)?;
                        ops::i32_store8(vm, 0, l53, 18u32, 97i32)?;
                        ops::i32_store8(vm, 0, l53, 19u32, 116i32)?;
                        ops::i32_store8(vm, 0, l53, 20u32, 32i32)?;
                        l54 = l53;
                        s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
                        l55 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                        l56 = s_i32_1;
                        ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                        ops::i32_store(vm, 0, l56, 4u32, 6i32)?;
                        ops::i32_store(vm, 0, l56, 8u32, 6i32)?;
                        ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l56, 16u32, l48)?;
                        ops::i32_store(vm, 0, l56, 20u32, l49)?;
                        ops::i32_store(vm, 0, l56, 24u32, l51)?;
                        ops::i32_store(vm, 0, l56, 28u32, l52)?;
                        ops::i32_store(vm, 0, l56, 32u32, l54)?;
                        ops::i32_store(vm, 0, l56, 36u32, l55)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l46, l56, host)?;
                        l57 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l58 = s_i32_0;
                        ops::i32_store8(vm, 0, l58, 0u32, l43)?;
                        ops::i32_store(vm, 0, l58, 4u32, l45)?;
                        ops::i32_store(vm, 0, l58, 8u32, l57)?;
                        l59 = l58;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l59);
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l60 = 1i32;
    l61 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l64 = s_i32_0;
    ops::i32_store8(vm, 0, l64, 0u32, l60)?;
    ops::i32_store(vm, 0, l64, 4u32, l61)?;
    ops::i32_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_2d790bbefaa7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 47i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l5 = s_i32_1;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l5, 16u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l5, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = 0i32;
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
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l10, 16u32, 7310236551100527949i64)?;
                    ops::i64_store(vm, 0, l10, 24u32, 7937348552704224615i64)?;
                    ops::i32_store8(vm, 0, l10, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l10, 33u32, 32i32)?;
                    l11 = l10;
                    l12 = l0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l13 = s_i32_1;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l13, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l13, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l13, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l13, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l13, 20u32, 32i32)?;
                    l14 = l13;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
                    l15 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l16 = s_i32_1;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l16, 16u32, 8029390870173543712i64)?;
                    ops::i64_store(vm, 0, l16, 24u32, 7599578511931940980i64)?;
                    ops::i32_store8(vm, 0, l16, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l16, 33u32, 104i32)?;
                    ops::i32_store8(vm, 0, l16, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l16, 35u32, 39i32)?;
                    ops::i32_store8(vm, 0, l16, 36u32, 58i32)?;
                    ops::i32_store8(vm, 0, l16, 37u32, 39i32)?;
                    l17 = l16;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l18 = s_i32_1;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l18, 16u32, l11)?;
                    ops::i32_store(vm, 0, l18, 20u32, l12)?;
                    ops::i32_store(vm, 0, l18, 24u32, l14)?;
                    ops::i32_store(vm, 0, l18, 28u32, l15)?;
                    ops::i32_store(vm, 0, l18, 32u32, l17)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l18, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l6)?;
                    ops::i32_store(vm, 0, l20, 4u32, l8)?;
                    ops::i32_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l21));
                } else {
                }
            }
            l22 = l0;
            l23 = l1;
            l24 = l2;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t0 = l22;
            let __t1 = l23;
            let __t2 = l24;
            return dispatch.tail_step_p_i32_i64_i64_ret_i32(c_map, 6usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l25 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l25, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 8299401204579854675i64)?;
            ops::i64_store(vm, 0, l31, 24u32, 2819381384230823781i64)?;
            ops::i32_store8(vm, 0, l31, 32u32, 110i32)?;
            ops::i32_store8(vm, 0, l31, 33u32, 115i32)?;
            ops::i32_store8(vm, 0, l31, 34u32, 32i32)?;
            l32 = l31;
            l33 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l34 = s_i32_1;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l34, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l34, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l34, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l34, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l34, 20u32, 32i32)?;
            l35 = l34;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
            l36 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l37, 24u32, 7593476289808375923i64)?;
            ops::i64_store(vm, 0, l37, 32u32, 2826614736256133484i64)?;
            ops::i64_store(vm, 0, l37, 40u32, 2334399978102269984i64)?;
            ops::i32_store8(vm, 0, l37, 48u32, 39i32)?;
            ops::i32_store8(vm, 0, l37, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l37, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l37, 51u32, 32i32)?;
            l38 = l37;
            l39 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l40, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l40, 17u32, 46i32)?;
            ops::i32_store8(vm, 0, l40, 18u32, 39i32)?;
            ops::i32_store8(vm, 0, l40, 19u32, 41i32)?;
            l41 = l40;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l42, 16u32, l32)?;
            ops::i32_store(vm, 0, l42, 20u32, l33)?;
            ops::i32_store(vm, 0, l42, 24u32, l35)?;
            ops::i32_store(vm, 0, l42, 28u32, l36)?;
            ops::i32_store(vm, 0, l42, 32u32, l38)?;
            ops::i32_store(vm, 0, l42, 36u32, l39)?;
            ops::i32_store(vm, 0, l42, 40u32, l41)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l27)?;
            ops::i32_store(vm, 0, l44, 4u32, l29)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l46 = s_i32_0;
    l47 = l1;
    l48 = l2;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    let __t3 = l46;
    let __t4 = l47;
    let __t5 = l48;
    return dispatch.tail_step_p_i32_i64_i64_ret_i32(c_map, 6usize, __t3, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_2d790bbefaa7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2d790bbefaa7_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9eab637dc9a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 10i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 8i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l6 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            l8 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l8, l6)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l5, l8, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(s_i32_1, 255i32), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, 1i64, host)?;
                    l8 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, 1i64, host)?;
            'blk_5: {
                if ops::i64_lt_u(s_i64_0, l2) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_34aef8d37718(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_456e030abad8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, l2, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l10 = s_i32_0;
    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
    ops::i32_store(vm, 0, l10, 4u32, l9)?;
    l11 = l10;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_3ad746820c83(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l6 = 1i32;
                    l7 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l6)?;
                    ops::i64_store(vm, 0, l10, 8u32, l7)?;
                    ops::i32_store(vm, 0, l10, 16u32, l9)?;
                    l11 = l10;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l11);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 12u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l12 = 0i32;
                    l13 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 45i32, host)?;
                    l15 = s_i32_1;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 29i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 29i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l15, 16u32, 2316929815529142823i64)?;
                    ops::i64_store(vm, 0, l15, 24u32, 8532478939282696548i64)?;
                    ops::i64_store(vm, 0, l15, 32u32, 7954884633607479397i64)?;
                    ops::i32_store8(vm, 0, l15, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l15, 41u32, 32i32)?;
                    ops::i32_store8(vm, 0, l15, 42u32, 97i32)?;
                    ops::i32_store8(vm, 0, l15, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l15, 44u32, 32i32)?;
                    l16 = l15;
                    s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_1, s_i64_2, host)?;
                    l17 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l18 = s_i32_1;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l18, 16u32, 8749489599638890784i64)?;
                    ops::i64_store(vm, 0, l18, 24u32, 7234319696884687136i64)?;
                    ops::i32_store8(vm, 0, l18, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l18, 33u32, 100i32)?;
                    ops::i32_store8(vm, 0, l18, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l18, 35u32, 114i32)?;
                    ops::i32_store8(vm, 0, l18, 36u32, 101i32)?;
                    ops::i32_store8(vm, 0, l18, 37u32, 99i32)?;
                    ops::i32_store8(vm, 0, l18, 38u32, 116i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 39i32, host)?;
                    l19 = s_i32_2;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 7311153513409575276i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 8531344011538953248i64)?;
                    ops::i32_store8(vm, 0, l19, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l19, 33u32, 108i32)?;
                    ops::i32_store8(vm, 0, l19, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l19, 35u32, 100i32)?;
                    ops::i32_store8(vm, 0, l19, 36u32, 101i32)?;
                    ops::i32_store8(vm, 0, l19, 37u32, 99i32)?;
                    ops::i32_store8(vm, 0, l19, 38u32, 108i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l20 = s_i32_3;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l20, 16u32, 8317708060514677345i64)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l20, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, s_i32_2, host)?;
                    l21 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 3i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l22, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l22, 16u32, l16)?;
                    ops::i32_store(vm, 0, l22, 20u32, l17)?;
                    ops::i32_store(vm, 0, l22, 24u32, l21)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l22, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l12)?;
                    ops::i64_store(vm, 0, l24, 8u32, l13)?;
                    ops::i32_store(vm, 0, l24, 16u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l26 = 1i32;
    l27 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store8(vm, 0, l30, 0u32, l26)?;
    ops::i64_store(vm, 0, l30, 8u32, l27)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_1d4a1b81233f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l4, 0i64) != 0 {
            l5 = 0i32;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 8751655681904373061i64)?;
            ops::i32_store8(vm, 0, l9, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l9, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l9, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l9, 29u32, 32i32)?;
            l10 = l9;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
            l11 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 20u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l5)?;
            ops::i32_store(vm, 0, l14, 4u32, l7)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 0i64, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i64_eq(l4, 1i64) != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l17, 16u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l18 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l20, 16u32, l19)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l18)?;
                    ops::i32_store(vm, 0, l24, 4u32, l21)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 117i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l26, 17u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l26, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 16u32, l28)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l27)?;
                    ops::i32_store(vm, 0, l33, 4u32, l30)?;
                    ops::i32_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l35 = s_i32_1;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l35, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l35, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l35, 18u32, 50i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l35, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l36 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 16u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l36)?;
                    ops::i32_store(vm, 0, l42, 4u32, l39)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l43);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l44, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l44, 17u32, 51i32)?;
            ops::i32_store8(vm, 0, l44, 18u32, 50i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l44, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l45 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 16u32, l46)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l45)?;
                    ops::i32_store(vm, 0, l51, 4u32, l48)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l52);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            vm.deduct_1(host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l53, 16u32, 105i32)?;
            ops::i32_store8(vm, 0, l53, 17u32, 54i32)?;
            ops::i32_store8(vm, 0, l53, 18u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l53, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l56, 16u32, l55)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l54)?;
                    ops::i32_store(vm, 0, l60, 4u32, l57)?;
                    ops::i32_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l61);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l62 = s_i32_1;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l62, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l62, 17u32, 54i32)?;
            ops::i32_store8(vm, 0, l62, 18u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l62, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l63 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l65, 16u32, l64)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store8(vm, 0, l69, 0u32, l63)?;
                    ops::i32_store(vm, 0, l69, 4u32, l66)?;
                    ops::i32_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l70);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l71 = s_i32_1;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l71, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l71, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l71, 18u32, 105i32)?;
            ops::i32_store8(vm, 0, l71, 19u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l71, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l72 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l74, 16u32, l73)?;
                    l75 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store8(vm, 0, l78, 0u32, l72)?;
                    ops::i32_store(vm, 0, l78, 4u32, l75)?;
                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l79);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l80 = s_i32_1;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l80, 16u32, 110i32)?;
            ops::i32_store8(vm, 0, l80, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l80, 18u32, 118i32)?;
            ops::i32_store8(vm, 0, l80, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l80, 20u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l80, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l81 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
                    l82 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l83, 16u32, l82)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    l86 = l85;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l81)?;
                    ops::i32_store(vm, 0, l87, 4u32, l84)?;
                    ops::i32_store(vm, 0, l87, 8u32, l86)?;
                    l88 = l87;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l88);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l89 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l89, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l89, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l89, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l90 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    l92 = l91;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                    l94 = s_i32_1;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l94, 16u32, 7161892327520362818i64)?;
                    ops::i64_store(vm, 0, l94, 24u32, 8223684453326921767i64)?;
                    ops::i32_store8(vm, 0, l94, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l94, 33u32, 113i32)?;
                    ops::i32_store8(vm, 0, l94, 34u32, 117i32)?;
                    ops::i32_store8(vm, 0, l94, 35u32, 105i32)?;
                    ops::i32_store8(vm, 0, l94, 36u32, 114i32)?;
                    ops::i32_store8(vm, 0, l94, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l94, 38u32, 115i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                    l95 = s_i32_2;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l95, 16u32, 8390891550143439136i64)?;
                    ops::i64_store(vm, 0, l95, 24u32, 8248105362141372776i64)?;
                    ops::i32_store8(vm, 0, l95, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l95, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l95, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l95, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l95, 36u32, 39i32)?;
                    ops::i32_store8(vm, 0, l95, 37u32, 100i32)?;
                    ops::i32_store8(vm, 0, l95, 38u32, 99i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                    l96 = s_i32_3;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l96, 16u32, 7526766700062260271i64)?;
                    ops::i64_store(vm, 0, l96, 24u32, 6998639069460983393i64)?;
                    ops::i32_store8(vm, 0, l96, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l96, 33u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l95, l96, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l94, s_i32_2, host)?;
                    l97 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
                    l98 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l99 = s_i32_1;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 16u32, l97)?;
                    ops::i32_store(vm, 0, l99, 20u32, l98)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l93, l99, host)?;
                    l100 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store8(vm, 0, l101, 0u32, l90)?;
                    ops::i32_store(vm, 0, l101, 4u32, l92)?;
                    ops::i32_store(vm, 0, l101, 8u32, l100)?;
                    l102 = l101;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l102);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l103 = s_i32_1;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l103, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l103, host)?;
            vm.deduct_1(host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                    l104 = s_i32_1;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l104, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l104, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l104, 18u32, 102i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l104, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                            l105 = s_i32_1;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l105, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l105, 17u32, 117i32)?;
                            ops::i32_store8(vm, 0, l105, 18u32, 112i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l105, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                                    l106 = s_i32_1;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l106, 16u32, 118i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l106, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l107 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l111 = s_i32_1;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l111, 16u32, 7310579615589884240i64)?;
                    ops::i64_store(vm, 0, l111, 24u32, 8751655591459055986i64)?;
                    ops::i32_store8(vm, 0, l111, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l111, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l111, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l111, 35u32, 39i32)?;
                    l112 = l111;
                    l113 = l16;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l114 = s_i32_1;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l114, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l114, 16u32, 8244249722772135975i64)?;
                    ops::i64_store(vm, 0, l114, 24u32, 8104636686847210341i64)?;
                    ops::i64_store(vm, 0, l114, 32u32, 7308626857453232229i64)?;
                    ops::i32_store8(vm, 0, l114, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l114, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l114, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l114, 43u32, 97i32)?;
                    ops::i32_store8(vm, 0, l114, 44u32, 116i32)?;
                    ops::i32_store8(vm, 0, l114, 45u32, 32i32)?;
                    l115 = l114;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
                    l116 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l117 = s_i32_1;
                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                    ops::i32_store(vm, 0, l117, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l117, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l117, 16u32, l112)?;
                    ops::i32_store(vm, 0, l117, 20u32, l113)?;
                    ops::i32_store(vm, 0, l117, 24u32, l115)?;
                    ops::i32_store(vm, 0, l117, 28u32, l116)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l110, l117, host)?;
                    l118 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store8(vm, 0, l119, 0u32, l107)?;
                    ops::i32_store(vm, 0, l119, 4u32, l109)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l119, 8u32, l118)?;
                    l120 = l119;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l120);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l121 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    l122 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l123 = s_i32_0;
                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                    ops::i32_store(vm, 0, l123, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l123, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l123, 16u32, l122)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l123, s_i32_1, host)?;
                    l124 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                    l126 = l125;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store8(vm, 0, l127, 0u32, l121)?;
                    ops::i32_store(vm, 0, l127, 4u32, l124)?;
                    ops::i32_store(vm, 0, l127, 8u32, l126)?;
                    l128 = l127;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l128);
                } else {
                }
            }
            l129 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l133 = s_i32_1;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l133, 16u32, 2336936577129475669i64)?;
            ops::i32_store8(vm, 0, l133, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l133, 25u32, 121i32)?;
            ops::i32_store8(vm, 0, l133, 26u32, 112i32)?;
            ops::i32_store8(vm, 0, l133, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l133, 28u32, 32i32)?;
            ops::i32_store8(vm, 0, l133, 29u32, 39i32)?;
            l134 = l133;
            l135 = l16;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l136 = s_i32_1;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l136, 16u32, 39i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l136, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l136, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l136, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l136, 20u32, 32i32)?;
            l137 = l136;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
            l138 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l139 = s_i32_1;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l139, 16u32, l134)?;
            ops::i32_store(vm, 0, l139, 20u32, l135)?;
            ops::i32_store(vm, 0, l139, 24u32, l137)?;
            ops::i32_store(vm, 0, l139, 28u32, l138)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l132, l139, host)?;
            l140 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l141 = s_i32_0;
            ops::i32_store8(vm, 0, l141, 0u32, l129)?;
            ops::i32_store(vm, 0, l141, 4u32, l131)?;
            ops::i32_store(vm, 0, l141, 8u32, l140)?;
            l142 = l141;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l142);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l143 = s_i32_1;
    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
    ops::i32_store(vm, 0, l143, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l143, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l143, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l143, 17u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l143, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i64_eq(l4, 2i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l144 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l144, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l145 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    l147 = l146;
                    s_i32_0 = ops::i32_load(vm, 0, l144, 8u32)?;
                    l148 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store8(vm, 0, l149, 0u32, l145)?;
                    ops::i32_store(vm, 0, l149, 4u32, l147)?;
                    ops::i32_store(vm, 0, l149, 8u32, l148)?;
                    l150 = l149;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l150);
                } else {
                }
            }
            l151 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l152 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l153 = s_i32_0;
            ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
            ops::i32_store(vm, 0, l153, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l153, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l153, 16u32, l152)?;
            s_i32_1 = ops::i32_load(vm, 0, l144, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l153, s_i32_1, host)?;
            l154 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l155 = s_i32_0;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            l156 = l155;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l157 = s_i32_0;
            ops::i32_store8(vm, 0, l157, 0u32, l151)?;
            ops::i32_store(vm, 0, l157, 4u32, l154)?;
            ops::i32_store(vm, 0, l157, 8u32, l156)?;
            l158 = l157;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l158);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l159 = s_i32_1;
    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
    ops::i32_store(vm, 0, l159, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l159, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l159, 16u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l159, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l160 = s_i32_1;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l160, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l160, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l160, 18u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l160, host)?;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l0, 1i64, l4, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_1d4a1b81233f(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            'blk_22: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l162 = l161;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l162);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l163 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
            ops::i32_store(vm, 0, l163, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l163, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l163, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l163, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
                }
            }
            l164 = s_i32_0;
            l165 = 1i32;
            l166 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l167, 16u32, l166)?;
            s_i32_1 = ops::i32_load(vm, 0, l161, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l167, s_i32_1, host)?;
            l168 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l169 = s_i32_0;
            ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
            ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
            l170 = l169;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l171 = s_i32_0;
            ops::i32_store8(vm, 0, l171, 0u32, l165)?;
            ops::i32_store(vm, 0, l171, 4u32, l168)?;
            ops::i32_store(vm, 0, l171, 8u32, l170)?;
            l172 = l171;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l172);
        } else {
        }
    }
    l173 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l174 = s_i32_0;
    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
    l175 = l174;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l176 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
    l177 = s_i32_1;
    ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
    ops::i32_store(vm, 0, l177, 4u32, 35i32)?;
    ops::i32_store(vm, 0, l177, 8u32, 35i32)?;
    ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l177, 16u32, 2336936577129475669i64)?;
    ops::i64_store(vm, 0, l177, 24u32, 7236850772719005539i64)?;
    ops::i64_store(vm, 0, l177, 32u32, 8026294580955149344i64)?;
    ops::i64_store(vm, 0, l177, 40u32, 8031153391590994798i64)?;
    ops::i32_store8(vm, 0, l177, 48u32, 114i32)?;
    ops::i32_store8(vm, 0, l177, 49u32, 32i32)?;
    ops::i32_store8(vm, 0, l177, 50u32, 39i32)?;
    l178 = l177;
    l179 = l16;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l180 = s_i32_1;
    ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
    ops::i32_store(vm, 0, l180, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l180, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l180, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l180, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l180, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l180, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l180, 20u32, 32i32)?;
    l181 = l180;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
    l182 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l183 = s_i32_1;
    ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
    ops::i32_store(vm, 0, l183, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l183, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l183, 16u32, l178)?;
    ops::i32_store(vm, 0, l183, 20u32, l179)?;
    ops::i32_store(vm, 0, l183, 24u32, l181)?;
    ops::i32_store(vm, 0, l183, 28u32, l182)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l176, l183, host)?;
    l184 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l185 = s_i32_0;
    ops::i32_store8(vm, 0, l185, 0u32, l173)?;
    ops::i32_store(vm, 0, l185, 4u32, l175)?;
    ops::i32_store(vm, 0, l185, 8u32, l184)?;
    l186 = l185;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l186);
    }

    #[inline(never)]
    pub fn f_a115b9bec3bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, s_i32_1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_eq(l12, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l12, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l11, s_i64_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 112i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l13, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l12, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l11, 0i64, s_i64_2, host)?;
    l19 = s_i32_0;
    l20 = l19;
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                l25 = s_i32_1;
                ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                ops::i32_store(vm, 0, l25, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l25, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                ops::i32_store8(vm, 0, l25, 16u32, 108i32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, l25, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
                        l26 = s_i32_1;
                        ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                        ops::i32_store(vm, 0, l26, 4u32, 3i32)?;
                        ops::i32_store(vm, 0, l26, 8u32, 3i32)?;
                        ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                        ops::i32_store8(vm, 0, l26, 16u32, 98i32)?;
                        ops::i32_store8(vm, 0, l26, 17u32, 117i32)?;
                        ops::i32_store8(vm, 0, l26, 18u32, 102i32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, l26, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_9: {
                                    if l1 != 0 {
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                                        l27 = s_i32_1;
                                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                        ops::i32_store(vm, 0, l27, 4u32, 6i32)?;
                                        ops::i32_store(vm, 0, l27, 8u32, 6i32)?;
                                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                        ops::i32_store8(vm, 0, l27, 16u32, 111i32)?;
                                        ops::i32_store8(vm, 0, l27, 17u32, 112i32)?;
                                        ops::i32_store8(vm, 0, l27, 18u32, 116i32)?;
                                        ops::i32_store8(vm, 0, l27, 19u32, 105i32)?;
                                        ops::i32_store8(vm, 0, l27, 20u32, 111i32)?;
                                        ops::i32_store8(vm, 0, l27, 21u32, 110i32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, l27, host)?;
                                        'blk_10: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
                                                l28 = s_i32_1;
                                                ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                                ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
                                                ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
                                                ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                                ops::i32_store8(vm, 0, l28, 16u32, 114i32)?;
                                                ops::i32_store8(vm, 0, l28, 17u32, 101i32)?;
                                                ops::i32_store8(vm, 0, l28, 18u32, 115i32)?;
                                                ops::i32_store8(vm, 0, l28, 19u32, 117i32)?;
                                                ops::i32_store8(vm, 0, l28, 20u32, 108i32)?;
                                                ops::i32_store8(vm, 0, l28, 21u32, 116i32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, l28, host)?;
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
                l29 = s_i32_0;
                'blk_11: {
                    if ops::i32_eqz(l29) != 0 {
                        l30 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l31 = s_i32_0;
                        ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                        ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                        l32 = l31;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l33 = s_i32_0;
                        ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                        ops::i32_store(vm, 0, l33, 4u32, l32)?;
                        l34 = l33;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l34);
                    } else {
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l35 = 1i32;
    l36 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l35)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    l38 = l37;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_58536ab42c8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, l4, host)?;
            l5 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l6 = s_i32_1;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l6, 16u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                    l7 = s_i32_1;
                    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                    ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l7, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l7, 17u32, 117i32)?;
                    ops::i32_store8(vm, 0, l7, 18u32, 102i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l7, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
                            l8 = s_i32_1;
                            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                            ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l8, 16u32, 111i32)?;
                            ops::i32_store8(vm, 0, l8, 17u32, 112i32)?;
                            ops::i32_store8(vm, 0, l8, 18u32, 116i32)?;
                            ops::i32_store8(vm, 0, l8, 19u32, 105i32)?;
                            ops::i32_store8(vm, 0, l8, 20u32, 111i32)?;
                            ops::i32_store8(vm, 0, l8, 21u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l8, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                                } else {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                                }
                            }
                        }
                    }
                }
            }
            l9 = s_i32_0;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l3, host)?;
            l3 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = l3;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_a8410a18d9c7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 3i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 6i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l4, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_eb3dd7d6e56f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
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
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l5)?;
            ops::i32_store(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i64_store(vm, 0, l11, 16u32, l9)?;
            ops::i32_store(vm, 0, l11, 24u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l12);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l13 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l17 = s_i32_0;
            l18 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l20, 24u32, 32i32)?;
            l21 = l20;
            l22 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l23, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l23, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l23, 26u32, 70i32)?;
            l24 = l23;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l25, 16u32, l21)?;
            ops::i32_store(vm, 0, l25, 20u32, l22)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l14)?;
            ops::i32_store(vm, 0, l27, 4u32, l16)?;
            ops::i32_store(vm, 0, l27, 8u32, l17)?;
            ops::i64_store(vm, 0, l27, 16u32, l18)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l13, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l32 = l31;
            l33 = l29;
            l34 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l36, 24u32, 32i32)?;
            l37 = l36;
            l38 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l39, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l39, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l39, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l39, 19u32, 32i32)?;
            l40 = l39;
            s_i64_1 = ops::i64_load(vm, 0, l29, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l29, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l41 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l42, 16u32, l37)?;
            ops::i32_store(vm, 0, l42, 20u32, l38)?;
            ops::i32_store(vm, 0, l42, 24u32, l40)?;
            ops::i32_store(vm, 0, l42, 28u32, l41)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l35, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l30)?;
            ops::i32_store(vm, 0, l44, 4u32, l32)?;
            ops::i32_store(vm, 0, l44, 8u32, l33)?;
            ops::i64_store(vm, 0, l44, 16u32, l34)?;
            ops::i32_store(vm, 0, l44, 24u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l45);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l46, 0i32, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l13, 1i64, host)?;
            l48 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
            l49 = s_i32_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(1i32) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l48, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l51 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            l53 = l52;
                            l54 = l29;
                            s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                            l55 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 16u32)?;
                            l56 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store8(vm, 0, l57, 0u32, l51)?;
                            ops::i32_store(vm, 0, l57, 4u32, l53)?;
                            ops::i32_store(vm, 0, l57, 8u32, l54)?;
                            ops::i64_store(vm, 0, l57, 16u32, l55)?;
                            ops::i32_store(vm, 0, l57, 24u32, l56)?;
                            l58 = l57;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l58);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
                    l48 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_8: {
                        if ops::i64_ge_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l59 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            l61 = l60;
                            l62 = l29;
                            l63 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
                            l65 = s_i32_1;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 33i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 33i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l65, 16u32, 7234315298837589589i64)?;
                            ops::i64_store(vm, 0, l65, 24u32, 2316884787986704160i64)?;
                            ops::i64_store(vm, 0, l65, 32u32, 7022364301955463540i64)?;
                            ops::i64_store(vm, 0, l65, 40u32, 8386019609746699378i64)?;
                            ops::i32_store8(vm, 0, l65, 48u32, 32i32)?;
                            l66 = l65;
                            s_i64_1 = ops::i64_load(vm, 0, l29, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l29, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                            l67 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l68, 16u32, l66)?;
                            ops::i32_store(vm, 0, l68, 20u32, l67)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l64, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store8(vm, 0, l70, 0u32, l59)?;
                            ops::i32_store(vm, 0, l70, 4u32, l61)?;
                            ops::i32_store(vm, 0, l70, 8u32, l62)?;
                            ops::i64_store(vm, 0, l70, 16u32, l63)?;
                            ops::i32_store(vm, 0, l70, 24u32, l69)?;
                            l71 = l70;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l71);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l48, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l49, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
                            l73 = s_i32_0;
                            l74 = 1i32;
                            l75 = l73;
                            l76 = l72;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l48, 1i64, host)?;
                            l77 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l80 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l80, 0u32, l74)?;
                            ops::i32_store(vm, 0, l80, 4u32, l75)?;
                            ops::i32_store(vm, 0, l80, 8u32, l76)?;
                            ops::i64_store(vm, 0, l80, 16u32, l77)?;
                            ops::i32_store(vm, 0, l80, 24u32, l79)?;
                            l81 = l80;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l81);
                        } else {
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l82 = s_i32_2;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l82, 16u32, 7814625398401037684i64)?;
                    ops::i32_store8(vm, 0, l82, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l82, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l82, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l82, 27u32, 116i32)?;
                    ops::i32_store8(vm, 0, l82, 28u32, 121i32)?;
                    ops::i32_store8(vm, 0, l82, 29u32, 112i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l82, 30u32, 101i32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_eb3dd7d6e56f(vm, dispatch, g_map, c_map, l0, l48, l82, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l83 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l84 = l83;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l84);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l49, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l83, 16u32)?;
                    l48 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    vm.deduct_1(host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l85, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l85, l46, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l29, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l29, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, s_i32_0, s_i64_1, s_i64_2, host)?;
    l86 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            l89 = l88;
            l90 = l29;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l13, 1i64, host)?;
            l91 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l93 = s_i32_0;
            ops::i32_store8(vm, 0, l93, 0u32, l87)?;
            ops::i32_store(vm, 0, l93, 4u32, l89)?;
            ops::i32_store(vm, 0, l93, 8u32, l90)?;
            ops::i64_store(vm, 0, l93, 16u32, l91)?;
            ops::i32_store(vm, 0, l93, 24u32, l92)?;
            l94 = l93;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l94);
        } else {
        }
    }
    l95 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
    l96 = s_i32_0;
    l97 = l29;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l13, 1i64, host)?;
    l98 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    l100 = l99;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l101 = s_i32_0;
    ops::i32_store8(vm, 0, l101, 0u32, l95)?;
    ops::i32_store(vm, 0, l101, 4u32, l96)?;
    ops::i32_store(vm, 0, l101, 8u32, l97)?;
    ops::i64_store(vm, 0, l101, 16u32, l98)?;
    ops::i32_store(vm, 0, l101, 24u32, l100)?;
    l102 = l101;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l102);
    }

    #[inline(never)]
    pub fn f_5177bcca4061(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l54: i64 = 0i64;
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
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l8 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l5)?;
            ops::i32_store(vm, 0, l10, 4u32, l7)?;
            ops::i64_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l12 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            l16 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l18, 24u32, 32i32)?;
            l19 = l18;
            l20 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l21, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l21, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l21, 26u32, 70i32)?;
            l22 = l21;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l19)?;
            ops::i32_store(vm, 0, l23, 20u32, l20)?;
            ops::i32_store(vm, 0, l23, 24u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l13)?;
            ops::i32_store(vm, 0, l25, 4u32, l15)?;
            ops::i64_store(vm, 0, l25, 8u32, l16)?;
            ops::i32_store(vm, 0, l25, 16u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l12, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            l31 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l33, 24u32, 32i32)?;
            l34 = l33;
            l35 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l36, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l36, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l36, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l36, 19u32, 32i32)?;
            l37 = l36;
            s_i64_1 = ops::i64_load(vm, 0, l27, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l27, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l38 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 16u32, l34)?;
            ops::i32_store(vm, 0, l39, 20u32, l35)?;
            ops::i32_store(vm, 0, l39, 24u32, l37)?;
            ops::i32_store(vm, 0, l39, 28u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l32, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l28)?;
            ops::i32_store(vm, 0, l41, 4u32, l30)?;
            ops::i64_store(vm, 0, l41, 8u32, l31)?;
            ops::i32_store(vm, 0, l41, 16u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l43, 0i32, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l12, l2, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l46 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    s_i64_0 = ops::i64_load(vm, 0, l45, 16u32)?;
                    l49 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 24u32)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store(vm, 0, l51, 4u32, l48)?;
                    ops::i64_store(vm, 0, l51, 8u32, l49)?;
                    ops::i32_store(vm, 0, l51, 16u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l52);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l53 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l45, 16u32)?;
            l54 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_ge_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    l58 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l60 = s_i32_1;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l60, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l60, 24u32, 7885074109413599008i64)?;
                    ops::i32_store8(vm, 0, l60, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l60, 33u32, 100i32)?;
                    ops::i32_store8(vm, 0, l60, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l60, 35u32, 97i32)?;
                    ops::i32_store8(vm, 0, l60, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l60, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l60, 38u32, 108i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l61 = s_i32_2;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 2338042707166961785i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 8751655595870811508i64)?;
                    ops::i32_store8(vm, 0, l61, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l61, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l61, 34u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 35u32, 102i32)?;
                    ops::i32_store8(vm, 0, l61, 36u32, 111i32)?;
                    ops::i32_store8(vm, 0, l61, 37u32, 114i32)?;
                    ops::i32_store8(vm, 0, l61, 38u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l60, l61, host)?;
                    l62 = s_i32_1;
                    l63 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l64, 16u32, 32i32)?;
                    ops::i32_store8(vm, 0, l64, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l64, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l64, 19u32, 32i32)?;
                    l65 = l64;
                    s_i64_1 = ops::i64_load(vm, 0, l53, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l53, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l66 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l67 = s_i32_1;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l67, 16u32, l62)?;
                    ops::i32_store(vm, 0, l67, 20u32, l63)?;
                    ops::i32_store(vm, 0, l67, 24u32, l65)?;
                    ops::i32_store(vm, 0, l67, 28u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l59, l67, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store8(vm, 0, l69, 0u32, l55)?;
                    ops::i32_store(vm, 0, l69, 4u32, l57)?;
                    ops::i64_store(vm, 0, l69, 8u32, l58)?;
                    ops::i32_store(vm, 0, l69, 16u32, l68)?;
                    l70 = l69;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l70);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l54, host)?;
            l71 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l71, 24u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l53, 24u32)?;
            'blk_7: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l71, 32u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l53, 40u32)?;
                    'blk_8: {
                        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                    l72 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                                    ops::i32_store(vm, 0, l72, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l72, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l72, 16u32, 58i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l72, host)?;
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
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l73 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    l75 = l74;
                    l76 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l78 = s_i32_1;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l78, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l78, 24u32, 8391438796423046944i64)?;
                    ops::i32_store8(vm, 0, l78, 32u32, 97i32)?;
                    ops::i32_store8(vm, 0, l78, 33u32, 99i32)?;
                    ops::i32_store8(vm, 0, l78, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l78, 35u32, 101i32)?;
                    ops::i32_store8(vm, 0, l78, 36u32, 100i32)?;
                    ops::i32_store8(vm, 0, l78, 37u32, 32i32)?;
                    ops::i32_store8(vm, 0, l78, 38u32, 105i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l79 = s_i32_2;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7310575200412986733i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 8243122676036565356i64)?;
                    ops::i32_store8(vm, 0, l79, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l79, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l79, 34u32, 117i32)?;
                    ops::i32_store8(vm, 0, l79, 35u32, 112i32)?;
                    ops::i32_store8(vm, 0, l79, 36u32, 108i32)?;
                    ops::i32_store8(vm, 0, l79, 37u32, 101i32)?;
                    ops::i32_store8(vm, 0, l79, 38u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l80 = s_i32_3;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l80, 16u32, 8245921732065524084i64)?;
                    ops::i32_store8(vm, 0, l80, 24u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l79, l80, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l78, s_i32_2, host)?;
                    l81 = s_i32_1;
                    l82 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l83 = s_i32_1;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l83, 16u32, 32i32)?;
                    ops::i32_store8(vm, 0, l83, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l83, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l83, 19u32, 32i32)?;
                    l84 = l83;
                    s_i64_1 = ops::i64_load(vm, 0, l53, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l53, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l85 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l86 = s_i32_1;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l86, 16u32, l81)?;
                    ops::i32_store(vm, 0, l86, 20u32, l82)?;
                    ops::i32_store(vm, 0, l86, 24u32, l84)?;
                    ops::i32_store(vm, 0, l86, 28u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l77, l86, host)?;
                    l87 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l73)?;
                    ops::i32_store(vm, 0, l88, 4u32, l75)?;
                    ops::i64_store(vm, 0, l88, 8u32, l76)?;
                    ops::i32_store(vm, 0, l88, 16u32, l87)?;
                    l89 = l88;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l89);
                } else {
                }
            }
            l90 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l91 = s_i32_0;
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l54, 1i64, host)?;
            l92 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l95 = s_i32_0;
            ops::i32_store8(vm, 0, l95, 0u32, l90)?;
            ops::i32_store(vm, 0, l95, 4u32, l91)?;
            ops::i64_store(vm, 0, l95, 8u32, l92)?;
            ops::i32_store(vm, 0, l95, 16u32, l94)?;
            l96 = l95;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l96);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l97 = s_i32_1;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l97, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l43, l97, host)?;
    l98 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l99 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            l102 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l104, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l104, 24u32, 8387498146749097760i64)?;
            ops::i32_store8(vm, 0, l104, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l104, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l104, 34u32, 32i32)?;
            l105 = l104;
            l106 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l107 = s_i32_1;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l107, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l107, 17u32, 39i32)?;
            l108 = l107;
            l109 = l43;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l110, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l110, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l110, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l110, 20u32, 32i32)?;
            l111 = l110;
            s_i64_1 = ops::i64_load(vm, 0, l27, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l27, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l112 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l113 = s_i32_1;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l113, 16u32, l105)?;
            ops::i32_store(vm, 0, l113, 20u32, l106)?;
            ops::i32_store(vm, 0, l113, 24u32, l108)?;
            ops::i32_store(vm, 0, l113, 28u32, l109)?;
            ops::i32_store(vm, 0, l113, 32u32, l111)?;
            ops::i32_store(vm, 0, l113, 36u32, l112)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l103, l113, host)?;
            l114 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l115 = s_i32_0;
            ops::i32_store8(vm, 0, l115, 0u32, l99)?;
            ops::i32_store(vm, 0, l115, 4u32, l101)?;
            ops::i64_store(vm, 0, l115, 8u32, l102)?;
            ops::i32_store(vm, 0, l115, 16u32, l114)?;
            l116 = l115;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l116);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
    ops::i32_store(vm, 0, l117, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l117, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l117, 16u32, 47i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l98, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l117, s_i32_1, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l27, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l27, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, s_i32_0, s_i64_1, s_i64_2, host)?;
    l118 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l118, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l119 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l12, 1i64, host)?;
            l122 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l118, 8u32)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l124 = s_i32_0;
            ops::i32_store8(vm, 0, l124, 0u32, l119)?;
            ops::i32_store(vm, 0, l124, 4u32, l121)?;
            ops::i64_store(vm, 0, l124, 8u32, l122)?;
            ops::i32_store(vm, 0, l124, 16u32, l123)?;
            l125 = l124;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l125);
        } else {
        }
    }
    l126 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l118, 4u32)?;
    l127 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l12, 1i64, host)?;
    l128 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    l130 = l129;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l131 = s_i32_0;
    ops::i32_store8(vm, 0, l131, 0u32, l126)?;
    ops::i32_store(vm, 0, l131, 4u32, l127)?;
    ops::i64_store(vm, 0, l131, 8u32, l128)?;
    ops::i32_store(vm, 0, l131, 16u32, l130)?;
    l132 = l131;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l132);
    }

    #[inline(never)]
    pub fn f_c1412d562b09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l88: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7019251881023990048i64)?;
            ops::i32_store8(vm, 0, l11, 40u32, 116i32)?;
            ops::i32_store8(vm, 0, l11, 41u32, 101i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
            l12 = s_i32_2;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8243122676036565356i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8367799624072000544i64)?;
            ops::i32_store8(vm, 0, l12, 32u32, 121i32)?;
            ops::i32_store8(vm, 0, l12, 33u32, 112i32)?;
            ops::i32_store8(vm, 0, l12, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 35u32, 32i32)?;
            ops::i32_store8(vm, 0, l12, 36u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 37u32, 116i32)?;
            ops::i32_store8(vm, 0, l12, 38u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
            l13 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l2, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l14 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l13)?;
            ops::i32_store(vm, 0, l15, 20u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l6)?;
            ops::i32_store(vm, 0, l17, 4u32, l8)?;
            ops::i64_store(vm, 0, l17, 8u32, l9)?;
            ops::i32_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
    l19 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l19, 24u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
    'blk_2: {
        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l2, 40u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 26i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7307199665625391392i64)?;
            ops::i32_store8(vm, 0, l25, 40u32, 100i32)?;
            ops::i32_store8(vm, 0, l25, 41u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l26 = s_i32_2;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 2337207817099045239i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 7021238698652559479i64)?;
            ops::i64_store(vm, 0, l26, 32u32, 8243122676036560227i64)?;
            ops::i32_store8(vm, 0, l26, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l26, 42u32, 117i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l27 = s_i32_3;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 7309475734889000048i64)?;
            ops::i32_store8(vm, 0, l27, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l27, 25u32, 97i32)?;
            ops::i32_store8(vm, 0, l27, 26u32, 116i32)?;
            ops::i32_store8(vm, 0, l27, 27u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l26, l27, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l25, s_i32_2, host)?;
            l28 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l2, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l2, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l29 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 16u32, l28)?;
            ops::i32_store(vm, 0, l30, 20u32, l29)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l20)?;
            ops::i32_store(vm, 0, l32, 4u32, l22)?;
            ops::i64_store(vm, 0, l32, 8u32, l23)?;
            ops::i32_store(vm, 0, l32, 16u32, l31)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            l37 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l39, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l39, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l39, 32u32, 8367813887724511520i64)?;
            ops::i64_store(vm, 0, l39, 40u32, 8104636686919299189i64)?;
            ops::i32_store8(vm, 0, l39, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l39, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l39, 50u32, 97i32)?;
            ops::i32_store8(vm, 0, l39, 51u32, 116i32)?;
            ops::i32_store8(vm, 0, l39, 52u32, 32i32)?;
            l40 = l39;
            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l41 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l42, 16u32, l40)?;
            ops::i32_store(vm, 0, l42, 20u32, l41)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l38, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l34)?;
            ops::i32_store(vm, 0, l44, 4u32, l36)?;
            ops::i64_store(vm, 0, l44, 8u32, l37)?;
            ops::i32_store(vm, 0, l44, 16u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l45);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l46 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l47 = s_i32_1;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l47, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l46, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l51 = l50;
            l52 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
            l54 = s_i32_1;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l54, 32u32, 8367813887724511520i64)?;
            ops::i64_store(vm, 0, l54, 40u32, 8104636686919299189i64)?;
            ops::i32_store8(vm, 0, l54, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l54, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l54, 50u32, 97i32)?;
            ops::i32_store8(vm, 0, l54, 51u32, 116i32)?;
            ops::i32_store8(vm, 0, l54, 52u32, 32i32)?;
            l55 = l54;
            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l56 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l57 = s_i32_1;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l57, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l57, 24u32, 39i32)?;
            l58 = l57;
            l59 = l46;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l60 = s_i32_1;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l60, 16u32, 39i32)?;
            l61 = l60;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l62 = s_i32_1;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l62, 16u32, l55)?;
            ops::i32_store(vm, 0, l62, 20u32, l56)?;
            ops::i32_store(vm, 0, l62, 24u32, l58)?;
            ops::i32_store(vm, 0, l62, 28u32, l59)?;
            ops::i32_store(vm, 0, l62, 32u32, l61)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l53, l62, host)?;
            l63 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l49)?;
            ops::i32_store(vm, 0, l64, 4u32, l51)?;
            ops::i64_store(vm, 0, l64, 8u32, l52)?;
            ops::i32_store(vm, 0, l64, 16u32, l63)?;
            l65 = l64;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l65);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l66, 47i32, host)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            l71 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l73 = s_i32_1;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 7594873770396181609i64)?;
            ops::i32_store8(vm, 0, l73, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l73, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l73, 34u32, 32i32)?;
            ops::i32_store8(vm, 0, l73, 35u32, 39i32)?;
            l74 = l73;
            l75 = l46;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l76 = s_i32_1;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l76, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l76, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l76, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l76, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l76, 20u32, 32i32)?;
            l77 = l76;
            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l78 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
            l79 = s_i32_1;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l79, 16u32, l74)?;
            ops::i32_store(vm, 0, l79, 20u32, l75)?;
            ops::i32_store(vm, 0, l79, 24u32, l77)?;
            ops::i32_store(vm, 0, l79, 28u32, l78)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l72, l79, host)?;
            l80 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l81 = s_i32_0;
            ops::i32_store8(vm, 0, l81, 0u32, l68)?;
            ops::i32_store(vm, 0, l81, 4u32, l70)?;
            ops::i64_store(vm, 0, l81, 8u32, l71)?;
            ops::i32_store(vm, 0, l81, 16u32, l80)?;
            l82 = l81;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l82);
        } else {
        }
    }
    'blk_7: {
        if l3 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 9usize, l66, s_i64_1, s_i64_2, l4, host)?;
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l83 = s_i32_3;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l83, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l83, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l83, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l83, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l83, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l66, s_i64_1, s_i64_2, l83, host)?;
        }
    }
    l84 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    'blk_8: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l85 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            l88 = l1;
            l89 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l90 = s_i32_0;
            ops::i32_store8(vm, 0, l90, 0u32, l85)?;
            ops::i32_store(vm, 0, l90, 4u32, l87)?;
            ops::i64_store(vm, 0, l90, 8u32, l88)?;
            ops::i32_store(vm, 0, l90, 16u32, l89)?;
            l91 = l90;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l91);
        } else {
        }
    }
    l92 = 1i32;
    l93 = l66;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l1, 1i64, host)?;
    l94 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
    ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
    l96 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l97 = s_i32_0;
    ops::i32_store8(vm, 0, l97, 0u32, l92)?;
    ops::i32_store(vm, 0, l97, 4u32, l93)?;
    ops::i64_store(vm, 0, l97, 8u32, l94)?;
    ops::i32_store(vm, 0, l97, 16u32, l96)?;
    l98 = l97;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l98);
    }

    #[inline(never)]
    pub fn f_61902bf00801(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l6, 2i64) != 0 {
            l7 = 0i32;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l13, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l13, 32u32, 7306080082322615649i64)?;
            ops::i64_store(vm, 0, l13, 40u32, 2338042659922867310i64)?;
            ops::i32_store8(vm, 0, l13, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l13, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l13, 50u32, 32i32)?;
            l14 = l13;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1, l2, host)?;
            l15 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l16, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l16, 24u32, 39i32)?;
            l17 = l16;
            l18 = l0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l19, 16u32, 39i32)?;
            l20 = l19;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 16u32, l14)?;
            ops::i32_store(vm, 0, l21, 20u32, l15)?;
            ops::i32_store(vm, 0, l21, 24u32, l17)?;
            ops::i32_store(vm, 0, l21, 28u32, l18)?;
            ops::i32_store(vm, 0, l21, 32u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l7)?;
            ops::i32_store(vm, 0, l23, 4u32, l9)?;
            ops::i32_store(vm, 0, l23, 8u32, l11)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l24);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l5, s_i64_1, host)?;
    l25 = s_i32_0;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l26 = s_i32_3;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l26, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l26, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l26, 19u32, 100i32)?;
    ops::i32_store8(vm, 0, l26, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l26, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l26, 22u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 7usize, l25, l1, l2, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            l33 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l28)?;
            ops::i32_store(vm, 0, l34, 4u32, l30)?;
            ops::i32_store(vm, 0, l34, 8u32, l32)?;
            ops::i32_store(vm, 0, l34, 12u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l35);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l5, 0i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l1, l2, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l37)?;
            ops::i32_store(vm, 0, l43, 4u32, l39)?;
            ops::i32_store(vm, 0, l43, 8u32, l41)?;
            ops::i32_store(vm, 0, l43, 12u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l44);
        } else {
        }
    }
    l45 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
    l46 = s_i32_0;
    l47 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l45)?;
    ops::i32_store(vm, 0, l50, 4u32, l46)?;
    ops::i32_store(vm, 0, l50, 8u32, l47)?;
    ops::i32_store(vm, 0, l50, 12u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_baddd49e678f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l22: i64 = 0i64;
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
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 1i64;
            l11 = 1i64;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l12 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l5)?;
            ops::i32_store(vm, 0, l14, 4u32, l7)?;
            ops::i32_store(vm, 0, l14, 8u32, l9)?;
            ops::i64_store(vm, 0, l14, 16u32, l10)?;
            ops::i64_store(vm, 0, l14, 24u32, l11)?;
            ops::i64_store(vm, 0, l14, 32u32, l12)?;
            ops::i32_store(vm, 0, l14, 40u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l15);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l16 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l17 = 0i32;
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
            l22 = 1i64;
            l23 = 1i64;
            l24 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 7939640879475861280i64)?;
            ops::i32_store8(vm, 0, l26, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l26, 33u32, 109i32)?;
            ops::i32_store8(vm, 0, l26, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l26, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l26, 36u32, 32i32)?;
            l27 = l26;
            l28 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l29, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l29, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l29, 26u32, 70i32)?;
            l30 = l29;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l31, 16u32, l27)?;
            ops::i32_store(vm, 0, l31, 20u32, l28)?;
            ops::i32_store(vm, 0, l31, 24u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l25, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l17)?;
            ops::i32_store(vm, 0, l33, 4u32, l19)?;
            ops::i32_store(vm, 0, l33, 8u32, l21)?;
            ops::i64_store(vm, 0, l33, 16u32, l22)?;
            ops::i64_store(vm, 0, l33, 24u32, l23)?;
            ops::i64_store(vm, 0, l33, 32u32, l24)?;
            ops::i32_store(vm, 0, l33, 40u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l16, host)?;
    l35 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l35, 24u32)?;
    l36 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l35, 32u32)?;
    l37 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l38 = 0i32;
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
            l43 = l36;
            l44 = l37;
            l45 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 7939640879475861280i64)?;
            ops::i32_store8(vm, 0, l47, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l47, 33u32, 109i32)?;
            ops::i32_store8(vm, 0, l47, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l47, 35u32, 39i32)?;
            ops::i32_store8(vm, 0, l47, 36u32, 32i32)?;
            l48 = l47;
            l49 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l50 = s_i32_1;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l50, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l50, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l50, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l50, 19u32, 32i32)?;
            l51 = l50;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
            l52 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l53, 16u32, l48)?;
            ops::i32_store(vm, 0, l53, 20u32, l49)?;
            ops::i32_store(vm, 0, l53, 24u32, l51)?;
            ops::i32_store(vm, 0, l53, 28u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l46, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l38)?;
            ops::i32_store(vm, 0, l55, 4u32, l40)?;
            ops::i32_store(vm, 0, l55, 8u32, l42)?;
            ops::i64_store(vm, 0, l55, 16u32, l43)?;
            ops::i64_store(vm, 0, l55, 24u32, l44)?;
            ops::i64_store(vm, 0, l55, 32u32, l45)?;
            ops::i32_store(vm, 0, l55, 40u32, l54)?;
            l56 = l55;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l56);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l57, 0i32, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l16, l2, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l60 = 0i32;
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
                    l65 = l36;
                    l66 = l37;
                    s_i64_0 = ops::i64_load(vm, 0, l59, 16u32)?;
                    l67 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 24u32)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store8(vm, 0, l69, 0u32, l60)?;
                    ops::i32_store(vm, 0, l69, 4u32, l62)?;
                    ops::i32_store(vm, 0, l69, 8u32, l64)?;
                    ops::i64_store(vm, 0, l69, 16u32, l65)?;
                    ops::i64_store(vm, 0, l69, 24u32, l66)?;
                    ops::i64_store(vm, 0, l69, 32u32, l67)?;
                    ops::i32_store(vm, 0, l69, 40u32, l68)?;
                    l70 = l69;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l70);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l59, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l59, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i64_1, s_i32_2, 0i32, 0i32, host)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l72 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    l77 = l36;
                    l78 = l37;
                    s_i64_0 = ops::i64_load(vm, 0, l71, 8u32)?;
                    l79 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l71, 16u32)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l72)?;
                    ops::i32_store(vm, 0, l81, 4u32, l74)?;
                    ops::i32_store(vm, 0, l81, 8u32, l76)?;
                    ops::i64_store(vm, 0, l81, 16u32, l77)?;
                    ops::i64_store(vm, 0, l81, 24u32, l78)?;
                    ops::i64_store(vm, 0, l81, 32u32, l79)?;
                    ops::i32_store(vm, 0, l81, 40u32, l80)?;
                    l82 = l81;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l82);
                } else {
                }
            }
            l83 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
            l85 = s_i32_0;
            l86 = l36;
            l87 = l37;
            s_i64_0 = ops::i64_load(vm, 0, l71, 8u32)?;
            l88 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l83)?;
            ops::i32_store(vm, 0, l91, 4u32, l84)?;
            ops::i32_store(vm, 0, l91, 8u32, l85)?;
            ops::i64_store(vm, 0, l91, 16u32, l86)?;
            ops::i64_store(vm, 0, l91, 24u32, l87)?;
            ops::i64_store(vm, 0, l91, 32u32, l88)?;
            ops::i32_store(vm, 0, l91, 40u32, l90)?;
            l92 = l91;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l92);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l57, l36, l37, host)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l94 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            l99 = l36;
            l100 = l37;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l16, 1i64, host)?;
            l101 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l93, 12u32)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l94)?;
            ops::i32_store(vm, 0, l103, 4u32, l96)?;
            ops::i32_store(vm, 0, l103, 8u32, l98)?;
            ops::i64_store(vm, 0, l103, 16u32, l99)?;
            ops::i64_store(vm, 0, l103, 24u32, l100)?;
            ops::i64_store(vm, 0, l103, 32u32, l101)?;
            ops::i32_store(vm, 0, l103, 40u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l104);
        } else {
        }
    }
    l105 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    l106 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l93, 8u32)?;
    l107 = s_i32_0;
    l108 = l36;
    l109 = l37;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l16, 1i64, host)?;
    l110 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    l112 = l111;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l113 = s_i32_0;
    ops::i32_store8(vm, 0, l113, 0u32, l105)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l113, 4u32, l106)?;
    ops::i32_store(vm, 0, l113, 8u32, l107)?;
    ops::i64_store(vm, 0, l113, 16u32, l108)?;
    ops::i64_store(vm, 0, l113, 24u32, l109)?;
    ops::i64_store(vm, 0, l113, 32u32, l110)?;
    ops::i32_store(vm, 0, l113, 40u32, l112)?;
    l114 = l113;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l114);
    }

    #[inline(never)]
    pub fn f_39df4217c7cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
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
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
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
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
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
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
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
            l20 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l22, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l22, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l22, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l22, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l22, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l22, 45u32, 32i32)?;
            l23 = l22;
            l24 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l25, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l25, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l25, 26u32, 70i32)?;
            l26 = l25;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l23)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l15)?;
            ops::i32_store(vm, 0, l29, 4u32, l17)?;
            ops::i32_store(vm, 0, l29, 8u32, l19)?;
            ops::i64_store(vm, 0, l29, 16u32, l20)?;
            ops::i32_store(vm, 0, l29, 24u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l14, host)?;
    l31 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l31, 24u32)?;
    l32 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
    l33 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l34 = 0i32;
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
            l39 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 7939640879475861280i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 7593667274555616609i64)?;
            ops::i32_store8(vm, 0, l41, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l41, 42u32, 105i32)?;
            ops::i32_store8(vm, 0, l41, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 44u32, 103i32)?;
            ops::i32_store8(vm, 0, l41, 45u32, 32i32)?;
            l42 = l41;
            l43 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l44, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l44, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l44, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l44, 19u32, 32i32)?;
            l45 = l44;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            l46 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l42)?;
            ops::i32_store(vm, 0, l47, 20u32, l43)?;
            ops::i32_store(vm, 0, l47, 24u32, l45)?;
            ops::i32_store(vm, 0, l47, 28u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l40, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l34)?;
            ops::i32_store(vm, 0, l49, 4u32, l36)?;
            ops::i32_store(vm, 0, l49, 8u32, l38)?;
            ops::i64_store(vm, 0, l49, 16u32, l39)?;
            ops::i32_store(vm, 0, l49, 24u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l51, 0i32, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l14, l2, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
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
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
                    l59 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 24u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store8(vm, 0, l61, 0u32, l54)?;
                    ops::i32_store(vm, 0, l61, 4u32, l56)?;
                    ops::i32_store(vm, 0, l61, 8u32, l58)?;
                    ops::i64_store(vm, 0, l61, 16u32, l59)?;
                    ops::i32_store(vm, 0, l61, 24u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l62);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l63 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l53, 16u32)?;
            l64 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_6: {
                if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l65 = 0i32;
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
                    l70 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 4207889692075435808i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l72, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l72, 34u32, 105i32)?;
                    ops::i32_store8(vm, 0, l72, 35u32, 109i32)?;
                    ops::i32_store8(vm, 0, l72, 36u32, 109i32)?;
                    ops::i32_store8(vm, 0, l72, 37u32, 101i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l73 = s_i32_2;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 2340020664395721060i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 8463425275436492385i64)?;
                    ops::i32_store8(vm, 0, l73, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l73, 33u32, 108i32)?;
                    ops::i32_store8(vm, 0, l73, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l73, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l73, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 37u32, 121i32)?;
                    ops::i32_store8(vm, 0, l73, 38u32, 112i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l74 = s_i32_3;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l74, 16u32, 101i32)?;
                    ops::i32_store8(vm, 0, l74, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l74, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l74, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 20u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l73, l74, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l72, s_i32_2, host)?;
                    l75 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l63, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l76 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l77 = s_i32_1;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l77, 16u32, l75)?;
                    ops::i32_store(vm, 0, l77, 20u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l71, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l65)?;
                    ops::i32_store(vm, 0, l79, 4u32, l67)?;
                    ops::i32_store(vm, 0, l79, 8u32, l69)?;
                    ops::i64_store(vm, 0, l79, 16u32, l70)?;
                    ops::i32_store(vm, 0, l79, 24u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l64, host)?;
            l81 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l81, 24u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
            'blk_7: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 40u32)?;
                    'blk_8: {
                        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l85 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    l86 = l85;
                    l87 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l89 = s_i32_1;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l89, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l89, 24u32, 4207889692075435808i64)?;
                    ops::i32_store8(vm, 0, l89, 32u32, 39i32)?;
                    ops::i32_store8(vm, 0, l89, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l89, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l89, 35u32, 116i32)?;
                    ops::i32_store8(vm, 0, l89, 36u32, 116i32)?;
                    ops::i32_store8(vm, 0, l89, 37u32, 97i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
                    l90 = s_i32_2;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 8388366761961285731i64)?;
                    ops::i64_store(vm, 0, l90, 24u32, 7595451752752488552i64)?;
                    ops::i32_store8(vm, 0, l90, 32u32, 116i32)?;
                    ops::i32_store8(vm, 0, l90, 33u32, 101i32)?;
                    ops::i32_store8(vm, 0, l90, 34u32, 115i32)?;
                    ops::i32_store8(vm, 0, l90, 35u32, 112i32)?;
                    ops::i32_store8(vm, 0, l90, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l90, 37u32, 99i32)?;
                    ops::i32_store8(vm, 0, l90, 38u32, 101i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
                    l91 = s_i32_3;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 8367813887724511520i64)?;
                    ops::i64_store(vm, 0, l91, 24u32, 8104636686919299189i64)?;
                    ops::i32_store8(vm, 0, l91, 32u32, 101i32)?;
                    ops::i32_store8(vm, 0, l91, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l91, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l91, 35u32, 116i32)?;
                    ops::i32_store8(vm, 0, l91, 36u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l90, l91, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l89, s_i32_2, host)?;
                    l92 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l63, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l63, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l93 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l94 = s_i32_1;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l94, 16u32, l92)?;
                    ops::i32_store(vm, 0, l94, 20u32, l93)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l88, l94, host)?;
                    l95 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l82)?;
                    ops::i32_store(vm, 0, l96, 4u32, l84)?;
                    ops::i32_store(vm, 0, l96, 8u32, l86)?;
                    ops::i64_store(vm, 0, l96, 16u32, l87)?;
                    ops::i32_store(vm, 0, l96, 24u32, l95)?;
                    l97 = l96;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l97);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l98 = s_i32_1;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l98, 16u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l98, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
            vm.deduct_1(host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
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
                    l105 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
                    l107 = s_i32_1;
                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                    ops::i32_store(vm, 0, l107, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l107, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l107, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l107, 24u32, 4207889692075435808i64)?;
                    ops::i64_store(vm, 0, l107, 32u32, 2338042707166961703i64)?;
                    ops::i64_store(vm, 0, l107, 40u32, 8751655595870811508i64)?;
                    ops::i32_store8(vm, 0, l107, 48u32, 112i32)?;
                    ops::i32_store8(vm, 0, l107, 49u32, 101i32)?;
                    ops::i32_store8(vm, 0, l107, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l107, 51u32, 97i32)?;
                    ops::i32_store8(vm, 0, l107, 52u32, 116i32)?;
                    ops::i32_store8(vm, 0, l107, 53u32, 32i32)?;
                    l108 = l107;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l109 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l110 = s_i32_1;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l110, 16u32, l108)?;
                    ops::i32_store(vm, 0, l110, 20u32, l109)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l106, l110, host)?;
                    l111 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store8(vm, 0, l112, 0u32, l100)?;
                    ops::i32_store(vm, 0, l112, 4u32, l102)?;
                    ops::i32_store(vm, 0, l112, 8u32, l104)?;
                    ops::i64_store(vm, 0, l112, 16u32, l105)?;
                    ops::i32_store(vm, 0, l112, 24u32, l111)?;
                    l113 = l112;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l113);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l114 = s_i32_1;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l114, 16u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l114, host)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l116 = 0i32;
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
                    l121 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l123 = s_i32_1;
                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                    ops::i32_store(vm, 0, l123, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l123, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l123, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l123, 24u32, 8387498146749097760i64)?;
                    ops::i64_store(vm, 0, l123, 32u32, 7594316270550413925i64)?;
                    ops::i32_store8(vm, 0, l123, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l123, 41u32, 103i32)?;
                    ops::i32_store8(vm, 0, l123, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l123, 43u32, 39i32)?;
                    l124 = l123;
                    s_i32_1 = ops::i32_load(vm, 0, l81, 4u32)?;
                    l125 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l126 = s_i32_1;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l126, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l126, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l126, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l126, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l126, 20u32, 32i32)?;
                    l127 = l126;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l128 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l129 = s_i32_1;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l129, 16u32, l124)?;
                    ops::i32_store(vm, 0, l129, 20u32, l125)?;
                    ops::i32_store(vm, 0, l129, 24u32, l127)?;
                    ops::i32_store(vm, 0, l129, 28u32, l128)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l122, l129, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l116)?;
                    ops::i32_store(vm, 0, l131, 4u32, l118)?;
                    ops::i32_store(vm, 0, l131, 8u32, l120)?;
                    ops::i64_store(vm, 0, l131, 16u32, l121)?;
                    ops::i32_store(vm, 0, l131, 24u32, l130)?;
                    l132 = l131;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l132);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l133, 47i32, host)?;
            l134 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l135 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    l137 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    l139 = l138;
                    l140 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l141 = s_i32_0;
                    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l142 = s_i32_1;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l142, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l142, 24u32, 2334956330750470498i64)?;
                    ops::i32_store8(vm, 0, l142, 32u32, 39i32)?;
                    l143 = l142;
                    l144 = l133;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l145 = s_i32_1;
                    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                    ops::i32_store(vm, 0, l145, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l145, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l145, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l145, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l145, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l145, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l145, 20u32, 32i32)?;
                    l146 = l145;
                    s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l147 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l148 = s_i32_1;
                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                    ops::i32_store(vm, 0, l148, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l148, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l148, 16u32, l143)?;
                    ops::i32_store(vm, 0, l148, 20u32, l144)?;
                    ops::i32_store(vm, 0, l148, 24u32, l146)?;
                    ops::i32_store(vm, 0, l148, 28u32, l147)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l141, l148, host)?;
                    l149 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store8(vm, 0, l150, 0u32, l135)?;
                    ops::i32_store(vm, 0, l150, 4u32, l137)?;
                    ops::i32_store(vm, 0, l150, 8u32, l139)?;
                    ops::i64_store(vm, 0, l150, 16u32, l140)?;
                    ops::i32_store(vm, 0, l150, 24u32, l149)?;
                    l151 = l150;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l151);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l81, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l81, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l152 = s_i32_3;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l152, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l152, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l152, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l152, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l152, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l152, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l152, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 14usize, l133, s_i64_1, s_i64_2, l152, host)?;
            l153 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l154 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                    l156 = l155;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                    l158 = l157;
                    l159 = l64;
                    l160 = l153;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store8(vm, 0, l161, 0u32, l154)?;
                    ops::i32_store(vm, 0, l161, 4u32, l156)?;
                    ops::i32_store(vm, 0, l161, 8u32, l158)?;
                    ops::i64_store(vm, 0, l161, 16u32, l159)?;
                    ops::i32_store(vm, 0, l161, 24u32, l160)?;
                    l162 = l161;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l162);
                } else {
                }
            }
            l163 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l164 = s_i32_0;
            l165 = l133;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l64, 1i64, host)?;
            l166 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            l168 = l167;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l169 = s_i32_0;
            ops::i32_store8(vm, 0, l169, 0u32, l163)?;
            ops::i32_store(vm, 0, l169, 4u32, l164)?;
            ops::i32_store(vm, 0, l169, 8u32, l165)?;
            ops::i64_store(vm, 0, l169, 16u32, l166)?;
            ops::i32_store(vm, 0, l169, 24u32, l168)?;
            l170 = l169;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l170);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l171 = s_i32_1;
    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
    ops::i32_store(vm, 0, l171, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l171, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l171, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l51, l171, host)?;
    l172 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l172, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l173 = 0i32;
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
            l178 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l179 = s_i32_0;
            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
            ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l180 = s_i32_1;
            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
            ops::i32_store(vm, 0, l180, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l180, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l180, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l180, 24u32, 8387498146749097760i64)?;
            ops::i64_store(vm, 0, l180, 32u32, 7594316270550413925i64)?;
            ops::i32_store8(vm, 0, l180, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l180, 41u32, 103i32)?;
            ops::i32_store8(vm, 0, l180, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l180, 43u32, 39i32)?;
            l181 = l180;
            l182 = l51;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l183 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
            ops::i32_store(vm, 0, l183, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l183, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l183, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l183, 17u32, 32i32)?;
            l184 = l183;
            l185 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l186 = s_i32_1;
            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
            ops::i32_store(vm, 0, l186, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l186, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l186, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l186, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l186, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l186, 19u32, 32i32)?;
            l187 = l186;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            l188 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l189 = s_i32_1;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l189, 16u32, l181)?;
            ops::i32_store(vm, 0, l189, 20u32, l182)?;
            ops::i32_store(vm, 0, l189, 24u32, l184)?;
            ops::i32_store(vm, 0, l189, 28u32, l185)?;
            ops::i32_store(vm, 0, l189, 32u32, l187)?;
            ops::i32_store(vm, 0, l189, 36u32, l188)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l179, l189, host)?;
            l190 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l191 = s_i32_0;
            ops::i32_store8(vm, 0, l191, 0u32, l173)?;
            ops::i32_store(vm, 0, l191, 4u32, l175)?;
            ops::i32_store(vm, 0, l191, 8u32, l177)?;
            ops::i64_store(vm, 0, l191, 16u32, l178)?;
            ops::i32_store(vm, 0, l191, 24u32, l190)?;
            l192 = l191;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l192);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, s_i32_0, l32, l33, host)?;
    l193 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l193, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l194 = 0i32;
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
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l14, 1i64, host)?;
            l199 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l193, 12u32)?;
            l200 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l201 = s_i32_0;
            ops::i32_store8(vm, 0, l201, 0u32, l194)?;
            ops::i32_store(vm, 0, l201, 4u32, l196)?;
            ops::i32_store(vm, 0, l201, 8u32, l198)?;
            ops::i64_store(vm, 0, l201, 16u32, l199)?;
            ops::i32_store(vm, 0, l201, 24u32, l200)?;
            l202 = l201;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l202);
        } else {
        }
    }
    l203 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
    l204 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l193, 8u32)?;
    l205 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l14, 1i64, host)?;
    l206 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l207 = s_i32_0;
    ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
    ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
    l208 = l207;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l209 = s_i32_0;
    ops::i32_store8(vm, 0, l209, 0u32, l203)?;
    ops::i32_store(vm, 0, l209, 4u32, l204)?;
    ops::i32_store(vm, 0, l209, 8u32, l205)?;
    ops::i64_store(vm, 0, l209, 16u32, l206)?;
    ops::i32_store(vm, 0, l209, 24u32, l208)?;
    l210 = l209;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l210);
    }

    #[inline(never)]
    pub fn f_d0b82160013a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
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
    let mut l102: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l10 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i64_store(vm, 0, l12, 16u32, l10)?;
            ops::i32_store(vm, 0, l12, 24u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l14 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l15 = 0i32;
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
            l20 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 2316932053765861189i64)?;
            l23 = l22;
            l24 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l25, 24u32, 69i32)?;
            ops::i32_store8(vm, 0, l25, 25u32, 79i32)?;
            ops::i32_store8(vm, 0, l25, 26u32, 70i32)?;
            l26 = l25;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l23)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l15)?;
            ops::i32_store(vm, 0, l29, 4u32, l17)?;
            ops::i32_store(vm, 0, l29, 8u32, l19)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l29, 16u32, l20)?;
            ops::i32_store(vm, 0, l29, 24u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l14, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = 0i32;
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
            l37 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l39 = s_i32_1;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l39, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l39, 32u32, 5789751322986311456i64)?;
            ops::i64_store(vm, 0, l39, 40u32, 2316932053765861189i64)?;
            l40 = l39;
            l41 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l42 = s_i32_1;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l42, 16u32, 32i32)?;
            ops::i32_store8(vm, 0, l42, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l42, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l42, 19u32, 32i32)?;
            l43 = l42;
            s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
            l44 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l45, 16u32, l40)?;
            ops::i32_store(vm, 0, l45, 20u32, l41)?;
            ops::i32_store(vm, 0, l45, 24u32, l43)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l45, 28u32, l44)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l38, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l32)?;
            ops::i32_store(vm, 0, l47, 4u32, l34)?;
            ops::i32_store(vm, 0, l47, 8u32, l36)?;
            ops::i64_store(vm, 0, l47, 16u32, l37)?;
            ops::i32_store(vm, 0, l47, 24u32, l46)?;
            l48 = l47;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l49 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l50 = s_i32_1;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l50, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l49, l50, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l52, 47i32, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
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
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    l59 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 22i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l61, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l61, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l61, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 36u32, 39i32)?;
                    ops::i32_store8(vm, 0, l61, 37u32, 84i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                    l62 = s_i32_2;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 22i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 22i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7308604896159551577i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 7598819853036232743i64)?;
                    ops::i32_store8(vm, 0, l62, 32u32, 102i32)?;
                    ops::i32_store8(vm, 0, l62, 33u32, 105i32)?;
                    ops::i32_store8(vm, 0, l62, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l62, 35u32, 114i32)?;
                    ops::i32_store8(vm, 0, l62, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l62, 37u32, 97i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                    l63 = s_i32_3;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l63, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l63, 17u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l61, s_i32_2, host)?;
                    l64 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l65 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l66, 24u32, 39i32)?;
                    l67 = l66;
                    l68 = l49;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l69, 16u32, 39i32)?;
                    l70 = l69;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l71, 16u32, l64)?;
                    ops::i32_store(vm, 0, l71, 20u32, l65)?;
                    ops::i32_store(vm, 0, l71, 24u32, l67)?;
                    ops::i32_store(vm, 0, l71, 28u32, l68)?;
                    ops::i32_store(vm, 0, l71, 32u32, l70)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l60, l71, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l54)?;
                    ops::i32_store(vm, 0, l73, 4u32, l56)?;
                    ops::i32_store(vm, 0, l73, 8u32, l58)?;
                    ops::i64_store(vm, 0, l73, 16u32, l59)?;
                    ops::i32_store(vm, 0, l73, 24u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l74);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l31, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l31, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l75 = s_i32_3;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l75, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l75, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l75, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l75, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l52, s_i64_1, s_i64_2, l75, host)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
            'blk_6: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l77 = 0i32;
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
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    l82 = l14;
                    l83 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l77)?;
                    ops::i32_store(vm, 0, l84, 4u32, l79)?;
                    ops::i32_store(vm, 0, l84, 8u32, l81)?;
                    ops::i64_store(vm, 0, l84, 16u32, l82)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    l85 = l84;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l85);
                } else {
                }
            }
            l86 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l87 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l88, 16u32, l87)?;
            l89 = l88;
            l90 = l52;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l14, 1i64, host)?;
            l91 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l86)?;
            ops::i32_store(vm, 0, l94, 4u32, l89)?;
            ops::i32_store(vm, 0, l94, 8u32, l90)?;
            ops::i64_store(vm, 0, l94, 16u32, l91)?;
            ops::i32_store(vm, 0, l94, 24u32, l93)?;
            l95 = l94;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l95);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l14, l2, host)?;
    l96 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            l101 = l100;
            s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
            l102 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l96, 40u32)?;
            l103 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l97)?;
            ops::i32_store(vm, 0, l104, 4u32, l99)?;
            ops::i32_store(vm, 0, l104, 8u32, l101)?;
            ops::i64_store(vm, 0, l104, 16u32, l102)?;
            ops::i32_store(vm, 0, l104, 24u32, l103)?;
            l105 = l104;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l105);
        } else {
        }
    }
    l106 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
    l108 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l96, 32u32)?;
    l109 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l112 = s_i32_0;
    ops::i32_store8(vm, 0, l112, 0u32, l106)?;
    ops::i32_store(vm, 0, l112, 4u32, l107)?;
    ops::i32_store(vm, 0, l112, 8u32, l108)?;
    ops::i64_store(vm, 0, l112, 16u32, l109)?;
    ops::i32_store(vm, 0, l112, 24u32, l111)?;
    vm.deduct_1(host)?;
    l113 = l112;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l113);
    }

    #[inline(never)]
    pub fn f_48571660fd40(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 19u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l7)?;
                    ops::i32_store(vm, 0, l11, 4u32, l9)?;
                    ops::i32_store(vm, 0, l11, 8u32, l10)?;
                    l12 = l11;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l12);
                } else {
                }
            }
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l14 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 16u32, l14)?;
            ops::i32_store(vm, 0, l16, 20u32, l15)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, s_i32_1, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l13)?;
            ops::i32_store(vm, 0, l20, 4u32, l17)?;
            ops::i32_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, 47i32, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 37i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l30, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l30, 24u32, 2838795405354805024i64)?;
                    ops::i32_store8(vm, 0, l30, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l30, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l30, 34u32, 114i32)?;
                    ops::i32_store8(vm, 0, l30, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l30, 36u32, 39i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l31 = s_i32_2;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 8027793038118183983i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 2827808041278665842i64)?;
                    ops::i32_store8(vm, 0, l31, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l31, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l31, 34u32, 116i32)?;
                    ops::i32_store8(vm, 0, l31, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l30, l31, host)?;
                    l32 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l1, l2, host)?;
                    l33 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l34, 24u32, 39i32)?;
                    l35 = l34;
                    l36 = l0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l37, 16u32, 39i32)?;
                    l38 = l37;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                    l39 = s_i32_1;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l39, 16u32, l32)?;
                    ops::i32_store(vm, 0, l39, 20u32, l33)?;
                    ops::i32_store(vm, 0, l39, 24u32, l35)?;
                    ops::i32_store(vm, 0, l39, 28u32, l36)?;
                    ops::i32_store(vm, 0, l39, 32u32, l38)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l39, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l26)?;
                    ops::i32_store(vm, 0, l41, 4u32, l28)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l42);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
            l43 = s_i32_3;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l43, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l43, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l43, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l43, 19u32, 100i32)?;
            ops::i32_store8(vm, 0, l43, 20u32, 105i32)?;
            ops::i32_store8(vm, 0, l43, 21u32, 110i32)?;
            ops::i32_store8(vm, 0, l43, 22u32, 103i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 10usize, l24, l1, l2, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l45 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    l48 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l45)?;
                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l50);
                } else {
                }
            }
            l51 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l52 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            vm.deduct_1(host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l54, 16u32, l52)?;
            ops::i32_store(vm, 0, l54, 20u32, l53)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l24, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l51)?;
            ops::i32_store(vm, 0, l58, 4u32, l55)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l60, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l60, l0, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    l62 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_ge_u(l62, 3i64) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l61, s_i64_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l63 = s_i32_1;
            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
            ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l63, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l63, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l63, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 2i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l61, 0i64, s_i64_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l1, l2, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l65 = l64;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l65);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l62, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l61, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l67)?;
                    ops::i32_store(vm, 0, l71, 4u32, l69)?;
                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l72);
                } else {
                }
            }
            l73 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l75, 16u32, l74)?;
            s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l75, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l73)?;
            ops::i32_store(vm, 0, l79, 4u32, l76)?;
            ops::i32_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l0, l1, l2, host)?;
    l81 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l82)?;
            ops::i32_store(vm, 0, l86, 4u32, l84)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l87);
        } else {
        }
    }
    l88 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l89 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l90, 16u32, l89)?;
    s_i32_1 = ops::i32_load(vm, 0, l81, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l90, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l81, 8u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l94 = s_i32_0;
    ops::i32_store8(vm, 0, l94, 0u32, l88)?;
    ops::i32_store(vm, 0, l94, 4u32, l91)?;
    ops::i32_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_d39069e581a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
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
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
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
    let mut l142: i64 = 0i64;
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
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 1i64;
            l10 = 1i64;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 8463496726545265440i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 4995107121216382322i64)?;
            ops::i64_store(vm, 0, l12, 48u32, 7881701972331615572i64)?;
            ops::i32_store8(vm, 0, l12, 56u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 57u32, 39i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l6)?;
            ops::i32_store(vm, 0, l14, 8u32, l8)?;
            ops::i64_store(vm, 0, l14, 16u32, l9)?;
            ops::i64_store(vm, 0, l14, 24u32, l10)?;
            ops::i64_store(vm, 0, l14, 32u32, l11)?;
            ops::i32_store(vm, 0, l14, 40u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l16, 24u32)?;
    l17 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l16, 32u32)?;
    l18 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l19 = 0i32;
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
            l24 = l17;
            l25 = l18;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l28, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l28, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l28, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 19i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l29, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l28, l29, host)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l30)?;
            ops::i32_store(vm, 0, l32, 20u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l19)?;
            ops::i32_store(vm, 0, l34, 4u32, l21)?;
            ops::i32_store(vm, 0, l34, 8u32, l23)?;
            ops::i64_store(vm, 0, l34, 16u32, l24)?;
            ops::i64_store(vm, 0, l34, 24u32, l25)?;
            ops::i64_store(vm, 0, l34, 32u32, l26)?;
            ops::i32_store(vm, 0, l34, 40u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l36 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l37 = s_i32_1;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l37, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l37, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l36, l37, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 0i32, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
                    l40 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, 4i64, host)?;
                    l41 = s_i32_0;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(1i32) != 0 {
                                break 'blk_5;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l40, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l43 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                    l45 = l44;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    l48 = l17;
                                    l49 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
                                    l50 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 16u32)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store8(vm, 0, l52, 0u32, l43)?;
                                    ops::i32_store(vm, 0, l52, 4u32, l45)?;
                                    ops::i32_store(vm, 0, l52, 8u32, l47)?;
                                    ops::i64_store(vm, 0, l52, 16u32, l48)?;
                                    ops::i64_store(vm, 0, l52, 24u32, l49)?;
                                    ops::i64_store(vm, 0, l52, 32u32, l50)?;
                                    ops::i32_store(vm, 0, l52, 40u32, l51)?;
                                    l53 = l52;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l53);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
                            l40 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_8: {
                                if ops::i64_ge_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l54 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                                    l58 = l57;
                                    l59 = l17;
                                    l60 = l18;
                                    l61 = l40;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                                    l63 = s_i32_1;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 31i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 31i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l63, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l63, 24u32, 2316884787986704160i64)?;
                                    ops::i64_store(vm, 0, l63, 32u32, 8367809545530271090i64)?;
                                    ops::i32_store8(vm, 0, l63, 40u32, 121i32)?;
                                    ops::i32_store8(vm, 0, l63, 41u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l63, 42u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l63, 43u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l63, 44u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l63, 45u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l63, 46u32, 32i32)?;
                                    l64 = l63;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
                                    l65 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l66 = s_i32_1;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l66, 16u32, l64)?;
                                    ops::i32_store(vm, 0, l66, 20u32, l65)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l62, l66, host)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store8(vm, 0, l68, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l68, 4u32, l56)?;
                                    ops::i32_store(vm, 0, l68, 8u32, l58)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l68, 16u32, l59)?;
                                    ops::i64_store(vm, 0, l68, 24u32, l60)?;
                                    ops::i64_store(vm, 0, l68, 32u32, l61)?;
                                    ops::i32_store(vm, 0, l68, 40u32, l67)?;
                                    l69 = l68;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l69);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l41, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
                                    l71 = s_i32_0;
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l40, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 16usize, l0, s_i64_1, l70, 1i32, l2, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                    'blk_10: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l73 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l74 = s_i32_0;
                                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                            l75 = l74;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                            l77 = l76;
                                            l78 = l17;
                                            l79 = l18;
                                            s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                            l80 = s_i64_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l72, 16u32)?;
                                            l81 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                            l82 = s_i32_0;
                                            ops::i32_store8(vm, 0, l82, 0u32, l73)?;
                                            ops::i32_store(vm, 0, l82, 4u32, l75)?;
                                            ops::i32_store(vm, 0, l82, 8u32, l77)?;
                                            ops::i64_store(vm, 0, l82, 16u32, l78)?;
                                            ops::i64_store(vm, 0, l82, 24u32, l79)?;
                                            ops::i64_store(vm, 0, l82, 32u32, l80)?;
                                            ops::i32_store(vm, 0, l82, 40u32, l81)?;
                                            l83 = l82;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l83);
                                        } else {
                                        }
                                    }
                                    l84 = 1i32;
                                    l85 = l71;
                                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                                    l86 = s_i32_0;
                                    l87 = l17;
                                    l88 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                    l89 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store8(vm, 0, l92, 0u32, l84)?;
                                    ops::i32_store(vm, 0, l92, 4u32, l85)?;
                                    ops::i32_store(vm, 0, l92, 8u32, l86)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l92, 16u32, l87)?;
                                    ops::i64_store(vm, 0, l92, 24u32, l88)?;
                                    ops::i64_store(vm, 0, l92, 32u32, l89)?;
                                    ops::i32_store(vm, 0, l92, 40u32, l91)?;
                                    l93 = l92;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l93);
                                } else {
                                }
                            }
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                            l94 = s_i32_2;
                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                            ops::i32_store(vm, 0, l94, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l94, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l94, 16u32, 7814625398401037684i64)?;
                            ops::i32_store8(vm, 0, l94, 24u32, 111i32)?;
                            ops::i32_store8(vm, 0, l94, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l94, 26u32, 32i32)?;
                            ops::i32_store8(vm, 0, l94, 27u32, 116i32)?;
                            ops::i32_store8(vm, 0, l94, 28u32, 121i32)?;
                            ops::i32_store8(vm, 0, l94, 29u32, 112i32)?;
                            ops::i32_store8(vm, 0, l94, 30u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 17usize, l0, l40, l94, host)?;
                            l95 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l96 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    l100 = l99;
                                    l101 = l17;
                                    l102 = l18;
                                    s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                                    l103 = s_i64_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 24u32)?;
                                    l104 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store8(vm, 0, l105, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l105, 4u32, l98)?;
                                    ops::i32_store(vm, 0, l105, 8u32, l100)?;
                                    ops::i64_store(vm, 0, l105, 16u32, l101)?;
                                    ops::i64_store(vm, 0, l105, 24u32, l102)?;
                                    ops::i64_store(vm, 0, l105, 32u32, l103)?;
                                    ops::i32_store(vm, 0, l105, 40u32, l104)?;
                                    l106 = l105;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l106);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l41, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                            l40 = s_i64_0;
                            continue 'blk_6;
                            break 'blk_6;
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
    ops::i32_store(vm, 0, l107, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l107, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l107, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l107, l36, host)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
    l109 = ops::i64_extend_i32_u(s_i32_0);
    'blk_12: {
        if ops::i64_lt_u(l109, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l108, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, l110, host)?;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l111 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l112 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            l113 = l112;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            l116 = l17;
            l117 = l18;
            l118 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l120 = s_i32_1;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l120, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l120, 24u32, 7308895194176254496i64)?;
            ops::i64_store(vm, 0, l120, 32u32, 8463496726545265440i64)?;
            ops::i32_store8(vm, 0, l120, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l120, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l120, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l121 = s_i32_2;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l121, 16u32, 5932740740838815271i64)?;
            ops::i64_store(vm, 0, l121, 24u32, 2316932053765861198i64)?;
            ops::i32_store8(vm, 0, l121, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l121, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l121, 34u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l120, l121, host)?;
            l122 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            l123 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l124 = s_i32_1;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l124, 16u32, 2334111957543952428i64)?;
            ops::i32_store8(vm, 0, l124, 24u32, 39i32)?;
            l125 = l124;
            l126 = l36;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l127 = s_i32_1;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l127, 16u32, 39i32)?;
            l128 = l127;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
            l129 = s_i32_1;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l129, 16u32, l122)?;
            ops::i32_store(vm, 0, l129, 20u32, l123)?;
            ops::i32_store(vm, 0, l129, 24u32, l125)?;
            ops::i32_store(vm, 0, l129, 28u32, l126)?;
            ops::i32_store(vm, 0, l129, 32u32, l128)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l119, l129, host)?;
            l130 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l131 = s_i32_0;
            ops::i32_store8(vm, 0, l131, 0u32, l111)?;
            ops::i32_store(vm, 0, l131, 4u32, l113)?;
            ops::i32_store(vm, 0, l131, 8u32, l115)?;
            ops::i64_store(vm, 0, l131, 16u32, l116)?;
            ops::i64_store(vm, 0, l131, 24u32, l117)?;
            ops::i64_store(vm, 0, l131, 32u32, l118)?;
            ops::i32_store(vm, 0, l131, 40u32, l130)?;
            l132 = l131;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l132);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 21usize, l109, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l108, s_i64_1, host)?;
    l133 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 22usize, l133, l17, l18, l2, host)?;
    l134 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
    'blk_14: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l135 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            l139 = l138;
            l140 = l17;
            l141 = l18;
            l142 = l1;
            l143 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l144 = s_i32_0;
            ops::i32_store8(vm, 0, l144, 0u32, l135)?;
            ops::i32_store(vm, 0, l144, 4u32, l137)?;
            ops::i32_store(vm, 0, l144, 8u32, l139)?;
            ops::i64_store(vm, 0, l144, 16u32, l140)?;
            ops::i64_store(vm, 0, l144, 24u32, l141)?;
            ops::i64_store(vm, 0, l144, 32u32, l142)?;
            ops::i32_store(vm, 0, l144, 40u32, l143)?;
            l145 = l144;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l145);
        } else {
        }
    }
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 21usize, l109, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 23usize, l108, 1i64, s_i64_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 24usize, s_i32_0, l17, l18, host)?;
    l146 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l147 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l148 = s_i32_0;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            l149 = l148;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l150 = s_i32_0;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            l151 = l150;
            l152 = l17;
            l153 = l18;
            l154 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
            l156 = s_i32_0;
            ops::i32_store8(vm, 0, l156, 0u32, l147)?;
            ops::i32_store(vm, 0, l156, 4u32, l149)?;
            ops::i32_store(vm, 0, l156, 8u32, l151)?;
            ops::i64_store(vm, 0, l156, 16u32, l152)?;
            ops::i64_store(vm, 0, l156, 24u32, l153)?;
            ops::i64_store(vm, 0, l156, 32u32, l154)?;
            ops::i32_store(vm, 0, l156, 40u32, l155)?;
            l157 = l156;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l157);
        } else {
        }
    }
    l158 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
    l159 = s_i32_0;
    l160 = l133;
    l161 = l17;
    l162 = l18;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l1, 1i64, host)?;
    l163 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
    l165 = l164;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l166 = s_i32_0;
    ops::i32_store8(vm, 0, l166, 0u32, l158)?;
    ops::i32_store(vm, 0, l166, 4u32, l159)?;
    ops::i32_store(vm, 0, l166, 8u32, l160)?;
    ops::i64_store(vm, 0, l166, 16u32, l161)?;
    ops::i64_store(vm, 0, l166, 24u32, l162)?;
    ops::i64_store(vm, 0, l166, 32u32, l163)?;
    ops::i32_store(vm, 0, l166, 40u32, l165)?;
    l167 = l166;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l167);
    }

    #[inline(never)]
    pub fn f_b2efa7accdd6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 47i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l5, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l5, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, s_i64_2, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l14 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l14);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l1, l2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l16);
    }

}
