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

//! Generated native Rust WebAssembly substitute chunk `85899_98092`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_fb409e9e8f31(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
            l1 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l1, 1114367i32), ops::i32_eq(l1, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                } else {
                    if ops::i32_eq(l1, l0) != 0 {
                        break 'blk_1;
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_172145690ed3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l4);
    l6 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            l0 = ops::i32_add(l0, l4);
            'blk_4: {
                if ops::i32_or(ops::i32_eq(l5, 1114367i32), ops::i32_eq(l5, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
                    l4 = s_i32_0;
                    l0 = ops::i32_add(l0, l4);
                } else {
                    'blk_5: {
                        if ops::i32_eq(l5, l2) != 0 {
                            l6 = ops::i32_add(l6, 1i32);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l5, l3) != 0 {
                                    l6 = ops::i32_sub(l6, 1i32);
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
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_d86ce0c20d7c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 1114382i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l2);
    l4 = l0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_and(ops::i32_or(ops::i32_lt_s(l3, 0i32), ops::i32_ge_u(l3, 1114112i32)), ops::i32_and(ops::i32_and(ops::i32_ne(l3, 1114367i32), ops::i32_ne(l3, 1116351i32)), ops::i32_ne(l3, 1114383i32))) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            l5 = s_i32_0;
            l0 = l5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            l0 = ops::i32_add(l0, l2);
            if ops::i32_eq(l3, 1114383i32) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i32_eq(l3, 1116351i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
                    l2 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l3 = s_i32_0;
                    l0 = ops::i32_add(l0, l2);
                }
            }
            'blk_6: {
                if ops::i32_eq(l3, 1114367i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
                    l2 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l3 = s_i32_0;
                    l0 = ops::i32_add(l0, l2);
                }
            }
            'blk_7: {
                if ops::i32_or(ops::i32_lt_s(l3, 0i32), ops::i32_ge_u(l3, 1114112i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l3, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, l4)?;
    ops::i32_store(vm, 0, l6, 4u32, ops::i32_sub(l5, l4))?;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 3usize, l6)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_d34e63a11334(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1114382i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l1 = s_i32_0;
            if ops::i32_eq(l1, 1114383i32) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i32_eq(l1, 1116351i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                }
            }
            'blk_4: {
                if ops::i32_eq(l1, 1114367i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                }
            }
            'blk_5: {
                if ops::i32_or(ops::i32_lt_s(l1, 0i32), ops::i32_ge_u(l1, 1114112i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_1648ce861b2f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 1116351i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l0 = s_i32_0;
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 1114367i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_8a752c86bf59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l0 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
            l1 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l1, 1114367i32), ops::i32_eq(l1, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l1, 1116318i32) != 0 {
                            l0 = ops::i32_add(l0, 1i32);
                        } else {
                            'blk_5: {
                                if ops::i32_eq(l1, 1116319i32) != 0 {
                                    l0 = ops::i32_sub(l0, 1i32);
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
    return Ok(());
    }

}
