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

//! Generated native Rust WebAssembly substitute chunk `85899_79292`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_4ebacdfe8a59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_s(l0, 0i32) != 0 {
            l0 = 8i32;
        }
    }
    l1 = ops::i32_and(ops::i32_add(l0, 7i32), -8i32);
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = ops::i32_add(l2, l1);
    'blk_2: {
        if ops::i32_lt_u(l3, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_3: {
        if ops::i32_gt_u(l3, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = ops::i32_shr_u(ops::i32_add(ops::i32_sub(l3, s_i32_1), 65535i32), 16i32);
            s_i32_0 = vm.memory_grow(0, l4, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, -1i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.memory_size(0)?;
            vm.set_mapped_i32(g_map, 1usize, ops::i32_shl(s_i32_0, 16i32))?;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    vm.memory_fill(0, l2, 0i32, l1, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d74503624918(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_ne(l1, l3) != 0 {
            return Ok(0i32);
        }
    }
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l4), 0u32)?;
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l4), 0u32)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    return Ok(0i32);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_d75d23feed4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_lt_s(l0, 16i32) != 0 {
            l0 = 16i32;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    ops::i32_store(vm, 0, l1, 0u32, s_i32_1)?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, l0)?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_547390343290(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l3 = s_i32_0;
    l4 = ops::i32_add(l2, l1);
    'blk_1: {
        if ops::i32_lt_u(l4, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_2: {
        if ops::i32_le_u(l4, l3) != 0 {
            return Ok(());
        }
    }
    l5 = ops::i32_shl(l3, 1i32);
    'blk_3: {
        if ops::i32_lt_u(l5, l4) != 0 {
            l5 = ops::i32_add(l4, 32i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l5, host)?;
    l6 = s_i32_0;
    'blk_4: {
        if ops::i32_gt_u(l2, 0i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
            vm.memory_copy(0, 0, l6, s_i32_1, l2, host)?;
        }
    }
    ops::i32_store(vm, 0, l0, 0u32, l6)?;
    ops::i32_store(vm, 0, l0, 8u32, l5)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_fa53cbc8b8e2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store8(vm, 0, ops::i32_add(s_i32_0, l2), 0u32, l1)?;
    ops::i32_store(vm, 0, l0, 4u32, ops::i32_add(l2, 1i32))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_88cb85784892(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_s(l2, 0i32) != 0 {
            return Ok(());
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, l2, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    vm.memory_copy(0, 0, ops::i32_add(s_i32_0, l3), l1, l2, host)?;
    ops::i32_store(vm, 0, l0, 4u32, ops::i32_add(l3, l2))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_fd23c86481e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 4i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store(vm, 0, ops::i32_add(s_i32_0, l2), 0u32, l1)?;
    ops::i32_store(vm, 0, l0, 4u32, ops::i32_add(l2, 4i32))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_28c9f00dfafe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    return Ok(ops::i32_shr_u(s_i32_0, 2i32));
    }

    #[inline(never)]
    pub fn f_d2638538dd5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_ge_u(l1, ops::i32_shr_u(s_i32_1, 2i32)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l1, 2i32)), 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_e7a4044f0d2b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_ge_u(l1, ops::i32_shr_u(s_i32_1, 2i32)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l1, 2i32)), 0u32, l2)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_330cc54dfe5f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 48i32, host)?;
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l1) != 0 {
                break 'blk_2;
            }
            s_i32_2 = ops::i32_rem_u(l1, 10i32)?;
            ops::i32_store8(vm, 0, ops::i32_add(l2, l3), 0u32, ops::i32_add(48i32, s_i32_2))?;
            s_i32_0 = ops::i32_div_u(l1, 10i32)?;
            l1 = s_i32_0;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l3) != 0 {
                break 'blk_4;
            }
            l3 = ops::i32_sub(l3, 1i32);
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l3), 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, s_i32_1, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_7895da414518(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l2, 95i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l2, 95i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l2, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l2, 95i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_d9114871321c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_eee47244ffea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, l1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_u(l2, 128i32) != 0 {
            vm.set_mapped_i32(g_map, 1usize, l2)?;
            vm.set_mapped_i32(g_map, 2usize, 1i32)?;
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_lt_u(l2, 194i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 255i32) != 0 {
            'blk_5: {
                if ops::i32_gt_u(ops::i32_add(l0, 2i32), l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
            l3 = s_i32_0;
            'blk_6: {
                if ops::i32_ne(ops::i32_and(l3, 192i32), 128i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l5 = ops::i32_and(ops::i32_shr_u(l3, 2i32), 15i32);
            l6 = ops::i32_add(8i32, l5);
            'blk_7: {
                if ops::i32_gt_u(ops::i32_add(l0, l6), l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l7 = 2i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l7), 0u32)?;
                    l8 = s_i32_0;
                    'blk_10: {
                        if ops::i32_ne(ops::i32_and(l8, 192i32), 128i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
            l4 = s_i32_0;
            'blk_11: {
                if ops::i32_eqz(l5) != 0 {
                    'blk_12: {
                        if ops::i32_eqz(ops::i32_and(l3, 3i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                } else {
                    'blk_13: {
                        if ops::i32_and(ops::i32_eqz(ops::i32_and(l3, 3i32)), ops::i32_eqz(ops::i32_and(l4, 60i32))) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            vm.set_mapped_i32(g_map, 1usize, -1i32)?;
            vm.set_mapped_i32(g_map, 2usize, l6)?;
            return Ok(l6);
        }
    }
    'blk_14: {
        if ops::i32_eq(ops::i32_and(l2, 224i32), 192i32) != 0 {
            l6 = 2i32;
            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 31i32));
            l10 = 128i64;
        } else {
            'blk_15: {
                if ops::i32_eq(ops::i32_and(l2, 240i32), 224i32) != 0 {
                    l6 = 3i32;
                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 15i32));
                    l10 = 2048i64;
                } else {
                    'blk_16: {
                        if ops::i32_eq(ops::i32_and(l2, 248i32), 240i32) != 0 {
                            l6 = 4i32;
                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 7i32));
                            l10 = 65536i64;
                        } else {
                            'blk_17: {
                                if ops::i32_eq(ops::i32_and(l2, 252i32), 248i32) != 0 {
                                    l6 = 5i32;
                                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 3i32));
                                    l10 = 2097152i64;
                                } else {
                                    'blk_18: {
                                        if ops::i32_eq(ops::i32_and(l2, 254i32), 252i32) != 0 {
                                            l6 = 6i32;
                                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 1i32));
                                            l10 = 67108864i64;
                                        } else {
                                            l6 = 7i32;
                                            l9 = 0i64;
                                            l10 = 2147483648i64;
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
    'blk_19: {
        if ops::i32_gt_u(ops::i32_add(l0, l6), l1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l7 = 1i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_20;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l7), 0u32)?;
            l8 = s_i32_0;
            'blk_22: {
                if ops::i32_ne(ops::i32_and(l8, 192i32), 128i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l9 = ops::i64_or(ops::i64_shl(l9, 6i64), ops::i64_extend_i32_u(ops::i32_and(l8, 63i32)));
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    'blk_23: {
        if ops::i64_lt_u(l9, l10) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_24: {
        if ops::i32_le_u(l6, 5i32) != 0 {
            vm.set_mapped_i32(g_map, 1usize, ops::i32_wrap_i64(l9))?;
        } else {
            vm.set_mapped_i32(g_map, 1usize, -1i32)?;
        }
    }
    vm.set_mapped_i32(g_map, 2usize, l6)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_dd4b9b886071(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_712ad35a2cd7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    l0 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    vm.set_mapped_i32(g_map, 0usize, ops::i32_add(s_i32_0, l0))?;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_556d5c51645b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
                if ops::i32_eq(l1, 1114367i32) != 0 {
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
    pub fn f_41df5ed7f23a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            if ops::i32_ge_u(s_i32_0, s_i32_1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
            l1 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l0 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l0, 1114358i32), ops::i32_eq(l0, 1114359i32)) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    vm.set_mapped_i32(g_map, 0usize, ops::i32_add(s_i32_0, l1))?;
                    dispatch.call_p_i32_ret_void(vm, c_map, 1usize, 1114360i32, host)?;
                    continue 'blk_2;
                } else {
                    'blk_4: {
                        if ops::i32_or(ops::i32_eq(l0, 1114361i32), ops::i32_eq(l0, 1114362i32)) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            vm.set_mapped_i32(g_map, 0usize, ops::i32_add(s_i32_0, l1))?;
                            dispatch.call_p_i32_ret_void(vm, c_map, 1usize, 1114363i32, host)?;
                            continue 'blk_2;
                        }
                    }
                }
            }
            break 'blk_1;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4bc571d6e4ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_61269a39499c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, l0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_64a505d9058e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_lt_u(l1, 128i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, l1, host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_le_u(l1, 2047i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(192i32, ops::i32_shr_u(l1, 6i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(l1, 63i32)), host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_le_u(l1, 65535i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(224i32, ops::i32_shr_u(l1, 12i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 6i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(l1, 63i32)), host)?;
            return Ok(());
        }
    }
    'blk_4: {
        if ops::i32_le_u(l1, 2097151i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(240i32, ops::i32_shr_u(l1, 18i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 12i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 6i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(l1, 63i32)), host)?;
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_le_u(l1, 67108863i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(248i32, ops::i32_shr_u(l1, 24i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 18i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 12i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_shr_u(l1, 6i32), 63i32)), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(l1, 63i32)), host)?;
            return Ok(());
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_9f0cfe077918(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114118i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 2228423i32, host)?;
    'blk_1: {
        if ops::i64_eqz(l1) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114239i32, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l2 = s_i32_0;
            l3 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i64_eqz(l1) != 0 {
                        break 'blk_2;
                    }
                    ops::i32_store8(vm, 0, ops::i32_add(l2, l3), 0u32, ops::i32_wrap_i64(ops::i64_and(l1, 63i64)))?;
                    l1 = ops::i64_shr_u(l1, 6i64);
                    l3 = ops::i32_add(l3, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l3) != 0 {
                        break 'blk_4;
                    }
                    l3 = ops::i32_sub(l3, 1i32);
                    s_i32_2 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l3), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_add(1114239i32, s_i32_2), host)?;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114119i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_b6465afc5c04(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ge_s(l1, 0i64) != 0 {
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 0usize, l0, l1, host)?;
            return Ok(());
        }
    }
    l2 = ops::i64_sub(0i64, l1);
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114118i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2228423i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114123i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i64_eqz(l2) != 0 {
                break 'blk_2;
            }
            ops::i32_store8(vm, 0, ops::i32_add(l3, l4), 0u32, ops::i32_wrap_i64(ops::i64_and(l2, 63i64)))?;
            l2 = ops::i64_shr_u(l2, 6i64);
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l4) != 0 {
                break 'blk_4;
            }
            l4 = ops::i32_sub(l4, 1i32);
            s_i32_2 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, l4), 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, ops::i32_add(1114239i32, s_i32_2), host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114119i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_0186faadc970(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                if ops::i32_eq(l5, 1114367i32) != 0 {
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
    pub fn f_33d9397a9e62(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1114374i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, 1114374i32, 1114375i32, host)?;
            return Ok(s_i32_0);
        } else {
            return Ok(ops::i32_add(l0, l2));
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ec9a541b51d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 1114671i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1114387i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1114387i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l0 = s_i32_0;
            if ops::i32_eq(l0, 1114672i32) != 0 {
                break 'blk_4;
            }
            'blk_6: {
                if ops::i32_ne(l0, 1114626i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_7: {
                if ops::i32_ne(s_i32_0, 1114422i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_8: {
                if ops::i32_ne(s_i32_0, 1114387i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l1 = s_i32_0;
            l2 = 0i32;
            l3 = 0i32;
            l4 = 0i32;
            l5 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
                    l0 = s_i32_0;
                    if ops::i32_eq(l0, 1114423i32) != 0 {
                        break 'blk_9;
                    }
                    'blk_11: {
                        if ops::i32_ne(l0, 1114424i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
                    l0 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l2) != 0 {
                            l3 = l0;
                        } else {
                            'blk_13: {
                                if ops::i32_eq(l2, 1i32) != 0 {
                                    l4 = l0;
                                } else {
                                    'blk_14: {
                                        if ops::i32_eq(l2, 2i32) != 0 {
                                            l5 = l0;
                                        } else {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l2 = ops::i32_add(l2, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_15: {
                if ops::i32_ne(s_i32_0, 1114424i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l6, s_i32_1, 1116039i32, 1116040i32, host)?;
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_16: {
                if ops::i32_ne(s_i32_0, 1114627i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l1)?;
            ops::i32_store(vm, 0, l8, 4u32, l2)?;
            ops::i32_store(vm, 0, l8, 8u32, l3)?;
            ops::i32_store(vm, 0, l8, 12u32, l4)?;
            ops::i32_store(vm, 0, l8, 16u32, l5)?;
            ops::i32_store(vm, 0, l8, 20u32, l6)?;
            ops::i32_store(vm, 0, l8, 24u32, ops::i32_sub(l7, l6))?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, s_i32_0, l8, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6f47c20babd2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
        if ops::i32_and(ops::i32_or(ops::i32_lt_s(l3, 0i32), ops::i32_ge_u(l3, 1114112i32)), ops::i32_and(ops::i32_ne(l3, 1114367i32), ops::i32_ne(l3, 1114383i32))) != 0 {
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
                if ops::i32_eq(l3, 1114367i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
                    l2 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l3 = s_i32_0;
                    l0 = ops::i32_add(l0, l2);
                }
            }
            'blk_6: {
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
    pub fn f_91b30e1f73f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 1114118i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l2);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 2228423i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l2);
    l4 = 0i64;
    l5 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            l0 = ops::i32_add(l0, l2);
            if ops::i32_eq(l3, 1114119i32) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i32_or(ops::i32_lt_u(l3, 1114239i32), ops::i32_gt_u(l3, 1114302i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l4 = ops::i64_or(ops::i64_shl(l4, 6i64), ops::i64_extend_i32_u(ops::i32_sub(l3, 1114239i32)));
            'blk_6: {
                if ops::i64_gt_u(l4, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    'blk_7: {
        if ops::i32_eqz(l5) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    vm.set_mapped_i32(g_map, 1usize, l0)?;
    return Ok(ops::i32_wrap_i64(l4));
    }

    #[inline(never)]
    pub fn f_faf19bb46630(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, 1114118i32, 1114119i32, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, l0, ops::i32_sub(l3, l0), host)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_f0f099e628c7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l4 = ops::i32_add(l0, l1);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l6 = ops::i32_add(l0, l8);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l6, l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1114422i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l6, l4, 1114422i32, 1114423i32, host)?;
            l6 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l13 = s_i32_0;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l13, l0, ops::i32_sub(l6, l0), host)?;
    l5 = ops::i32_sub(l4, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l5, l4, host)?;
    l8 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1114373i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l6, l5, host)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l13, l6, l8, host)?;
            l6 = ops::i32_add(l6, l8);
            'blk_6: {
                if ops::i32_and(ops::i32_ge_u(l9, 1114759i32), ops::i32_lt_u(l9, 1115015i32)) != 0 {
                    l10 = ops::i32_sub(l9, 1114759i32);
                    'blk_7: {
                        if ops::i32_and(ops::i32_ge_u(l10, 2i32), ops::i32_le_u(l10, 4i32)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l5, host)?;
                            l7 = s_i32_0;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l13, l6, ops::i32_sub(l7, l6), host)?;
                            l6 = l7;
                        } else {
                            'blk_8: {
                                if ops::i32_or(ops::i32_or(ops::i32_eq(l10, 16i32), ops::i32_eq(l10, 18i32)), ops::i32_eq(l10, 210i32)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l5, host)?;
                                    l11 = s_i32_0;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l6 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, l11, host)?;
                                    l12 = s_i32_0;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l13, ops::i64_extend_i32_u(l12), host)?;
                                } else {
                                    'blk_9: {
                                        if ops::i32_or(ops::i32_eq(l10, 35i32), ops::i32_eq(l10, 36i32)) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l5, host)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                            l6 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l11, host)?;
                                            l12 = s_i32_0;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l13, ops::i64_extend_i32_u(l12), host)?;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_or(ops::i32_or(ops::i32_eq(l10, 12i32), ops::i32_eq(l10, 13i32)), ops::i32_or(ops::i32_and(ops::i32_ge_u(l10, 32i32), ops::i32_le_u(l10, 34i32)), ops::i32_and(ops::i32_ge_u(l10, 63i32), ops::i32_le_u(l10, 68i32)))) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                                    l6 = s_i32_0;
                                                } else {
                                                    'blk_11: {
                                                        if ops::i32_eq(l10, 14i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l6, l5, 1114422i32, 1114423i32, host)?;
                                                            l7 = s_i32_0;
                                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l13, l6, ops::i32_sub(l7, l6), host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l7, l5, l13, host)?;
                                                            l6 = s_i32_0;
                                                        } else {
                                                            'blk_12: {
                                                                if ops::i32_or(ops::i32_eq(l10, 17i32), ops::i32_eq(l10, 19i32)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                                                    l6 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                                                    l6 = s_i32_0;
                                                                } else {
                                                                    'blk_13: {
                                                                        if ops::i32_eq(l10, 28i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l5, host)?;
                                                                            l7 = s_i32_0;
                                                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l13, l6, ops::i32_sub(l7, l6), host)?;
                                                                            l6 = l7;
                                                                        } else {
                                                                            'blk_14: {
                                                                                if ops::i32_and(ops::i32_ge_u(l10, 40i32), ops::i32_le_u(l10, 62i32)) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                                                                    l6 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                                                                    l6 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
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
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'blk_15: {
                        if ops::i32_and(ops::i32_ge_u(l9, 1115271i32), ops::i32_lt_u(l9, 1115527i32)) != 0 {
                            l10 = ops::i32_sub(l9, 1115271i32);
                            'blk_16: {
                                if ops::i32_or(ops::i32_or(ops::i32_eq(l10, 8i32), ops::i32_eq(l10, 10i32)), ops::i32_or(ops::i32_eq(l10, 12i32), ops::i32_eq(l10, 14i32))) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                    l6 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                    l6 = s_i32_0;
                                } else {
                                    'blk_17: {
                                        if ops::i32_or(ops::i32_or(ops::i32_eq(l10, 9i32), ops::i32_eq(l10, 11i32)), ops::i32_or(ops::i32_eq(l10, 13i32), ops::i32_and(ops::i32_ge_u(l10, 15i32), ops::i32_le_u(l10, 17i32)))) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l6, l5, l13, host)?;
                                            l6 = s_i32_0;
                                        }
                                    }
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
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, 1114373i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_da980388ffdf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(l3);
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_74a18af904ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_s(l6, 0i32) != 0 {
            return Ok(l6);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l0)?;
    ops::i32_store(vm, 0, l7, 4u32, l1)?;
    ops::i32_store(vm, 0, l7, 8u32, l2)?;
    ops::i32_store(vm, 0, l7, 12u32, l3)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l5)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l7, host)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_804bcb3bffee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l5 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_s(l5, 0i32) != 0 {
            return Ok(l5);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 3usize, l4, 0i64, host)?;
    s_i32_2 = ops::i32_load(vm, 0, l3, 0u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l4, 0u32)?;
    s_i32_5 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_e685034a7b1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, l0)?;
    ops::i32_store(vm, 0, l3, 4u32, l1)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l3, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_6541423a5010(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    ops::i32_store(vm, 0, l3, 8u32, l1)?;
    ops::i32_store(vm, 0, l3, 12u32, l2)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_3e8bb7d3e66d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l5 = s_i32_0;
    l8 = 0i32;
    l9 = -1i32;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            'blk_3: {
                if ops::i32_and(ops::i32_eq(s_i32_0, l0), ops::i32_eq(s_i32_1, l1)) != 0 {
                    l14 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
                    'blk_4: {
                        if ops::i32_and(ops::i32_ge_u(l1, 1i32), ops::i32_ne(s_i32_1, l2)) != 0 {
                            l14 = 0i32;
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                    'blk_5: {
                        if ops::i32_and(ops::i32_ge_u(l1, 2i32), ops::i32_ne(s_i32_1, l3)) != 0 {
                            l14 = 0i32;
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l7, 16u32)?;
                    'blk_6: {
                        if ops::i32_and(ops::i32_ge_u(l1, 3i32), ops::i32_ne(s_i32_1, l4)) != 0 {
                            l14 = 0i32;
                        }
                    }
                    'blk_7: {
                        if l14 != 0 {
                            l8 = l7;
                            l9 = l6;
                            break 'blk_1;
                        }
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_8: {
        if ops::i32_eqz(l8) != 0 {
            l10 = 0i32;
            l6 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_11: {
                        if ops::i32_eq(s_i32_0, l0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                            l11 = s_i32_0;
                            'blk_12: {
                                if ops::i32_ge_u(l11, 2i32) != 0 {
                                    'blk_13: {
                                        if ops::i32_eq(l11, 2i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
                                        }
                                    }
                                    l12 = s_i32_0;
                                    l13 = ops::i32_sub(l11, 1i32);
                                    'blk_14: {
                                        if ops::i32_and(ops::i32_eq(l12, 1114387i32), ops::i32_and(ops::i32_gt_u(l1, l13), ops::i32_gt_u(l13, l10))) != 0 {
                                            l14 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                                            'blk_15: {
                                                if ops::i32_ne(s_i32_0, l2) != 0 {
                                                    l14 = 0i32;
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                                            'blk_16: {
                                                if ops::i32_and(ops::i32_ge_u(l13, 2i32), ops::i32_ne(s_i32_1, l3)) != 0 {
                                                    l14 = 0i32;
                                                }
                                            }
                                            'blk_17: {
                                                if l14 != 0 {
                                                    l10 = l13;
                                                    l8 = l7;
                                                    l9 = l6;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
        }
    }
    'blk_18: {
        if ops::i32_eqz(l8) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
    'blk_19: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            return Ok(ops::i32_sub(s_i32_0, 1i32));
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 98i32, l9, host)?;
    l30 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 20u32)?;
    l15 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l8, 24u32)?;
    l16 = ops::i32_add(l15, s_i32_1);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l16, host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_20: {
        if ops::i32_ne(s_i32_0, 1116039i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l17 = ops::i32_add(l15, l19);
    l18 = ops::i32_sub(l16, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l18, l16, host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_21: {
        if ops::i32_ne(s_i32_0, 1116040i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_22: {
        if ops::i32_eq(s_i32_0, 1114372i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, l31, host)?;
            l34 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l34, l17, ops::i32_sub(l18, l17), host)?;
            ops::i32_store(vm, 0, l8, 28u32, ops::i32_add(l34, 1i32))?;
            return Ok(l34);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_23: {
        if ops::i32_ne(s_i32_0, 1114671i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l17 = ops::i32_add(l17, l19);
    l18 = ops::i32_sub(l18, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l18, ops::i32_add(l18, 4i32), host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_24: {
        if ops::i32_ne(s_i32_0, 1114672i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_25: {
        if ops::i32_eq(s_i32_0, 1114118i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, 1114118i32, 1114119i32, host)?;
            l17 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, 4i32, 1852399981i64, 0i64, host)?;
    l32 = s_i32_0;
    l35 = -1i32;
    'blk_26: {
        'blk_27: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l18) != 0 {
                break 'blk_26;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            'blk_28: {
                if ops::i32_ne(s_i32_0, 1114626i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l17 = ops::i32_add(l17, l19);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l17, l18, host)?;
            l17 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l26 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l27 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            'blk_29: {
                if ops::i32_ne(s_i32_0, 1114424i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l17 = ops::i32_add(l17, l19);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l20 = s_i32_0;
            'blk_30: {
                if ops::i32_eq(l20, 1114118i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, 1114118i32, 1114119i32, host)?;
                    l29 = s_i32_0;
                    s_i32_3 = ops::i32_load(vm, 0, l28, 0u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l28, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l26, l27, s_i32_3, s_i32_4, l17, ops::i32_sub(l29, l17), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l21, s_i32_1, host)?;
                    l17 = l29;
                } else {
                    'blk_31: {
                        if ops::i32_ne(l20, 1114372i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, 1114372i32, 1114373i32, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l26, l27, l32, 4i32, host)?;
                    l33 = s_i32_0;
                    'blk_32: {
                        if l33 != 0 {
                            l26 = l30;
                            l27 = l31;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l26, l27, host)?;
                    l34 = s_i32_0;
                    'blk_33: {
                        if ops::i32_lt_s(l34, 0i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l26, l27, host)?;
                            l34 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l23, l34, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l24, l17, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l25, ops::i32_sub(l29, l17), host)?;
                        }
                    }
                    'blk_34: {
                        if l33 != 0 {
                            l35 = l34;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l22, l34, host)?;
                    l17 = l29;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            'blk_35: {
                if ops::i32_ne(s_i32_0, 1114627i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l17 = ops::i32_add(l17, l19);
            continue 'blk_27;
            break 'blk_27;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l23, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_36: {
        'blk_37: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_36;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l24, l6, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, l22, l21, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l23, l6, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, l36, s_i32_2, host)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_37;
            break 'blk_37;
        }
    }
    'blk_38: {
        if ops::i32_lt_s(l35, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    ops::i32_store(vm, 0, l8, 28u32, ops::i32_add(l35, 1i32))?;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_8f9c715219eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            return Ok(ops::i32_sub(s_i32_0, 1i32));
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, 1116692i32, 2i32, 1116689i32, 2228427i32, 0i32, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, 6i32, 109330211561823i64, 0i64, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, 6i32, host)?;
    l1 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_s(l1, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    vm.set_mapped_i32(g_map, 0usize, ops::i32_add(l1, 1i32))?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_13c50591527a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l0 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l0, 8i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
            l1 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, l0)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l0 = ops::i32_add(l0, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, 10i32)?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 2i32)?;
    ops::i32_store(vm, 0, l1, 16u32, 0i32)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, l1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_966d8361bd59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_eq(l0, 0i32), ops::i32_eq(l0, 1i32)) != 0 {
            return Ok(0i32);
        }
    }
    'blk_2: {
        if ops::i32_or(ops::i32_eq(l0, 6i32), ops::i32_eq(l0, 7i32)) != 0 {
            return Ok(2228434i32);
        }
    }
    return Ok(2228432i32);
    }

    #[inline(never)]
    pub fn f_e6f145d2611f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_eq(l0, 0i32), ops::i32_eq(l0, 1i32)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_2: {
        if ops::i32_or(ops::i32_eq(l0, 2i32), ops::i32_eq(l0, 3i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_or(ops::i32_eq(l0, 6i32), ops::i32_eq(l0, 7i32)) != 0 {
            return Ok(8i32);
        }
    }
    return Ok(4i32);
    }

    #[inline(never)]
    pub fn f_33b48f17c740(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 1i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 8i32) != 0 {
            return Ok(3i32);
        }
    }
    return Ok(2i32);
    }

    #[inline(never)]
    pub fn f_d421a00c320b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    return Ok(ops::i32_and(ops::i32_ge_u(l0, 2i32), ops::i32_le_u(l0, 7i32)));
    }

    #[inline(never)]
    pub fn f_50006699423b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, 2i32) != 0 {
            return Ok(2229648i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 3i32) != 0 {
            return Ok(2228427i32);
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 4i32) != 0 {
            return Ok(2228432i32);
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 5i32) != 0 {
            return Ok(2228431i32);
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 6i32) != 0 {
            return Ok(2228434i32);
        }
    }
    'blk_6: {
        if ops::i32_eq(l0, 7i32) != 0 {
            return Ok(2228433i32);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_5a3faeac83cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_and(ops::i32_ne(l0, 11i32), ops::i32_or(ops::i32_eq(l1, 0i32), ops::i32_eq(l1, 1i32))) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 8i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_4: {
                if ops::i32_and(ops::i32_eq(s_i32_0, l0), ops::i32_eq(s_i32_1, l1)) != 0 {
                    return Ok(l3);
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, l0)?;
    ops::i32_store(vm, 0, l4, 4u32, l1)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l4, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_3a91befe1b31(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(8i32);
        }
    }
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1, ops::i32_shl(l4, 2i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_4: {
                if ops::i32_or(ops::i32_eq(l8, 0i32), ops::i32_eq(l8, 1i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 8i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_5;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_7: {
                if ops::i32_and(ops::i32_eq(s_i32_0, 10i32), ops::i32_eq(s_i32_1, l0)) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    l7 = s_i32_0;
                    l6 = 1i32;
                    l4 = 0i32;
                    'blk_8: {
                        'blk_9: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l4, l0) != 0 {
                                break 'blk_8;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_shl(l4, 2i32)), 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, ops::i32_add(l1, ops::i32_shl(l4, 2i32)), 0u32)?;
                            'blk_10: {
                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                    l6 = 0i32;
                                    break 'blk_8;
                                }
                            }
                            l4 = ops::i32_add(l4, 1i32);
                            continue 'blk_9;
                            break 'blk_9;
                        }
                    }
                    'blk_11: {
                        if l6 != 0 {
                            return Ok(l3);
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, 10i32)?;
    ops::i32_store(vm, 0, l5, 4u32, l0)?;
    ops::i32_store(vm, 0, l5, 8u32, l1)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l5, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_bae6c4cc11cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 11i32, l0, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_11b30357cf34(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                if ops::i32_eq(l1, 1114367i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                }
            }
            'blk_4: {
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
    'blk_5: {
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
    pub fn f_155dfdd84805(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1114623i32, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 2228453i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1114422i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1114628i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 2228452i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_5: {
        if ops::i32_ne(s_i32_0, 1114625i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l0 = s_i32_0;
    l2 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            'blk_8: {
                if ops::i32_gt_u(l2, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 47i32, host)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_9: {
                if ops::i32_ne(s_i32_0, 1114623i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_10: {
                if ops::i32_ne(s_i32_0, 2228452i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_11: {
                if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, 1114374i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_13: {
                if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_14: {
                if ops::i32_ne(s_i32_0, 1114375i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
                    l1 = s_i32_0;
                    if ops::i32_eq(l1, 1114373i32) != 0 {
                        break 'blk_15;
                    }
                    'blk_17: {
                        if ops::i32_eq(l1, 1114367i32) != 0 {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
                            l1 = s_i32_0;
                        }
                    }
                    'blk_18: {
                        if ops::i32_or(ops::i32_lt_s(l1, 0i32), ops::i32_ge_u(l1, 1114112i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, host)?;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            'blk_19: {
                if ops::i32_ne(s_i32_0, 1114624i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l1 = s_i32_0;
            if ops::i32_eq(l1, 1114423i32) != 0 {
                break 'blk_6;
            }
            'blk_20: {
                if ops::i32_ne(l1, 1114625i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_21: {
        if ops::i32_ne(s_i32_0, 1114624i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_ea41b7a8febc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    'blk_1: {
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
    pub fn f_613b304afd80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            vm.set_mapped_i32(g_map, 0usize, 0i32)?;
            return Ok(0i32);
        } else {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            return Ok(s_i32_0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_d8deb7c2abe4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1114382i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l0 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, 0i32)?;
            return Ok(l0);
        } else {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l0 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, 1i32)?;
            return Ok(l0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_d3b67f4a1993(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    l0 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_1acadfed1aa1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 2229649i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 0i32)?;
            return Ok(l1);
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 2229650i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            return Ok(l1);
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 2229648i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 2i32)?;
            return Ok(l1);
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 2228427i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 3i32)?;
            return Ok(l1);
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 2228432i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 4i32)?;
            return Ok(l1);
        }
    }
    'blk_6: {
        if ops::i32_eq(l0, 2228431i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 5i32)?;
            return Ok(l1);
        }
    }
    'blk_7: {
        if ops::i32_eq(l0, 2228434i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 6i32)?;
            return Ok(l1);
        }
    }
    'blk_8: {
        if ops::i32_eq(l0, 2228433i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 7i32)?;
            return Ok(l1);
        }
    }
    'blk_9: {
        if ops::i32_eq(l0, 1116688i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 8i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_1acadfed1aa1(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_10: {
        if ops::i32_eq(l0, 1116689i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 9i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_1acadfed1aa1(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_11: {
        if ops::i32_eq(l0, 1116784i32) != 0 {
            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114422i32, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114374i32, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114387i32, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114375i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, 1114423i32) != 0 {
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_1acadfed1aa1(vm, dispatch, g_map, c_map, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                            if ops::i32_eq(s_i32_0, 1114423i32) != 0 {
                                break 'blk_13;
                            }
                            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114424i32, host)?;
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 2usize, 1114423i32, host)?;
            ops::i32_store(vm, 0, l1, 0u32, 10i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_15: {
        if ops::i32_eq(l0, 1116785i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
            l3 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = l1;
            'blk_16: {
                if s_i32_1 != 0 {
                    s_i32_1 = 13i32;
                } else {
                    s_i32_1 = 12i32;
                }
            }
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 4u32, l3)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_7f54a2e12062(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    l1 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1114123i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
            l1 = 1i32;
        }
    }
    l3 = 0i64;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
            l2 = s_i32_0;
            if ops::i32_eq(l2, 1114119i32) != 0 {
                break 'blk_2;
            }
            'blk_4: {
                if ops::i32_or(ops::i32_lt_u(l2, 1114239i32), ops::i32_gt_u(l2, 1114302i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            'blk_5: {
                if ops::i64_ne(ops::i64_shr_u(l3, 58i64), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l3 = ops::i64_or(ops::i64_shl(l3, 6i64), ops::i64_extend_i32_u(ops::i32_sub(l2, 1114239i32)));
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if ops::i32_eqz(l4) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_7: {
        if ops::i32_eq(l0, 2228427i32) != 0 {
            'blk_8: {
                if ops::i32_or(l1, ops::i64_gt_u(l3, 255i64)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l5 = 3i32;
            l6 = l3;
        } else {
            'blk_9: {
                if ops::i32_eq(l0, 2228431i32) != 0 {
                    'blk_10: {
                        if ops::i32_or(l1, ops::i64_gt_u(l3, 4294967295i64)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l5 = 5i32;
                    l6 = ops::i64_extend_i32_s(ops::i32_wrap_i64(l3));
                } else {
                    'blk_11: {
                        if ops::i32_eq(l0, 2228432i32) != 0 {
                            l5 = 4i32;
                            'blk_12: {
                                if l1 != 0 {
                                    'blk_13: {
                                        if ops::i64_gt_u(l3, 2147483648i64) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l6 = ops::i64_sub(0i64, l3);
                                } else {
                                    'blk_14: {
                                        if ops::i64_gt_u(l3, 2147483647i64) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l6 = l3;
                                }
                            }
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l0, 2228433i32) != 0 {
                                    'blk_16: {
                                        if l1 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l5 = 7i32;
                                    l6 = l3;
                                } else {
                                    'blk_17: {
                                        if ops::i32_ne(l0, 2228434i32) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l5 = 6i32;
                                    'blk_18: {
                                        if l1 != 0 {
                                            'blk_19: {
                                                if ops::i64_gt_u(l3, i64::MIN) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            l6 = ops::i64_sub(0i64, l3);
                                        } else {
                                            'blk_20: {
                                                if ops::i64_gt_u(l3, 9223372036854775807i64) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            l6 = l3;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 4u32, l5)?;
    ops::i64_store(vm, 0, l7, 24u32, l6)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_43cf5caf9c17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(l0, 8i32), host)?;
    l2 = s_i32_0;
    l1 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l3 = ops::i32_sub(s_i32_0, 1114239i32);
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l4 = ops::i32_sub(s_i32_0, 1114239i32);
            'blk_3: {
                if ops::i32_or(ops::i32_gt_u(l3, 63i32), ops::i32_gt_u(l4, 63i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_or(ops::i32_shl(l3, 2i32), ops::i32_shr_u(l4, 4i32)), host)?;
            'blk_4: {
                if ops::i32_ge_u(l1, 3i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l5 = ops::i32_sub(s_i32_0, 1114239i32);
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l6 = ops::i32_sub(s_i32_0, 1114239i32);
                    'blk_5: {
                        if ops::i32_or(ops::i32_gt_u(l5, 63i32), ops::i32_gt_u(l6, 63i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(255i32, ops::i32_or(ops::i32_shl(l4, 4i32), ops::i32_shr_u(l5, 2i32))), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(255i32, ops::i32_or(ops::i32_shl(l5, 6i32), l6)), host)?;
                    l1 = ops::i32_sub(l1, 3i32);
                } else {
                    'blk_6: {
                        if ops::i32_eq(l1, 2i32) != 0 {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            l5 = ops::i32_sub(s_i32_0, 1114239i32);
                            'blk_7: {
                                if ops::i32_gt_u(l5, 63i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            'blk_8: {
                                if ops::i32_ne(s_i32_0, 1114307i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(255i32, ops::i32_or(ops::i32_shl(l4, 4i32), ops::i32_shr_u(l5, 2i32))), host)?;
                            l1 = 0i32;
                        } else {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            'blk_9: {
                                if ops::i32_ne(s_i32_0, 1114307i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            'blk_10: {
                                if ops::i32_ne(s_i32_0, 1114307i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l1 = 0i32;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_11: {
        if ops::i32_ne(s_i32_0, 1114316i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, 3i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
    ops::i32_store(vm, 0, l7, 4u32, s_i32_1)?;
    ops::i32_store(vm, 0, l7, 8u32, l0)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_4db1f08a40ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
                if ops::i32_eq(l1, 1114367i32) != 0 {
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

    #[inline(never)]
    pub fn f_65651829745a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 48i32, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l0, 0u32, 1i32)?;
        } else {
            'blk_2: {
                if ops::i32_ne(l1, 1114630i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l0, 0u32, 0i32)?;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 4u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 8u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    ops::i32_store(vm, 0, l0, 12u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 16u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 20u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l2 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116317i32) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            ops::i32_store(vm, 0, l3, 0u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l3, 4u32, l4)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l3, 8u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l3, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    ops::i32_store(vm, 0, l0, 24u32, l2)?;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116318i32) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            dispatch.call_p_unit_ret_void(vm, c_map, 8usize, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
    ops::i32_store(vm, 0, l0, 28u32, s_i32_1)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 10usize, 1116316i32, host)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_caac38434896(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_or(ops::i32_or(ops::i32_or(ops::i32_eq(l0, 1116629i32), ops::i32_eq(l0, 1116636i32)), ops::i32_or(ops::i32_eq(l0, 1116644i32), ops::i32_eq(l0, 1116655i32))), ops::i32_or(ops::i32_and(ops::i32_ge_u(l0, 1116641i32), ops::i32_le_u(l0, 1116643i32)), ops::i32_eq(l0, 1116697i32)));
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_bc3388e625a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_2 = ops::i32_or(ops::i32_and(ops::i32_ge_u(l0, 1116645i32), ops::i32_le_u(l0, 1116652i32)), ops::i32_or(ops::i32_or(ops::i32_eq(l0, 1116656i32), ops::i32_eq(l0, 1116658i32)), ops::i32_and(ops::i32_ge_u(l0, 1116693i32), ops::i32_le_u(l0, 1116695i32))));
    s_i32_0 = ops::i32_or(ops::i32_or(ops::i32_and(ops::i32_ge_u(l0, 1116624i32), ops::i32_le_u(l0, 1116625i32)), ops::i32_and(ops::i32_ge_u(l0, 1116626i32), ops::i32_le_u(l0, 1116628i32))), ops::i32_or(ops::i32_or(ops::i32_and(ops::i32_ge_u(l0, 1116630i32), ops::i32_le_u(l0, 1116635i32)), ops::i32_and(ops::i32_ge_u(l0, 1116637i32), ops::i32_le_u(l0, 1116640i32))), s_i32_2));
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_f202c43059f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
            return Ok(l1);
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 1114630i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
            return Ok(l1);
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 1114118i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 1114315i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 1116690i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 4i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116691i32) != 0 {
                        break 'blk_6;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116691i32, host)?;
            ops::i32_store(vm, 0, l1, 8u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_8: {
        if ops::i32_eq(l0, 1116327i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            l4 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l4, l3) != 0 {
                        break 'blk_9;
                    }
                    'blk_11: {
                        if ops::i32_gt_u(l4, 0i32) != 0 {
                            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1114424i32, host)?;
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    l4 = ops::i32_add(l4, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116328i32, host)?;
            ops::i32_store(vm, 0, l1, 0u32, 5i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_12: {
        if ops::i32_eq(l0, 1116331i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, 6i32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116332i32) != 0 {
                        break 'blk_13;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116332i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l1, 16u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_16: {
        if ops::i32_eq(l0, 1116659i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 7i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_17: {
        if ops::i32_eq(l0, 1116660i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 8i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_18: {
        if ops::i32_eq(l0, 1116692i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 9i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_19: {
        if ops::i32_eq(l0, 1116314i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 10i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 12u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_21: {
        if ops::i32_eq(l0, 1116310i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 11i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 16u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_23: {
        if ops::i32_eq(l0, 1116311i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 12i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_24: {
        if ops::i32_eq(l0, 1116313i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 13i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_25: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    vm.deduct_1(host)?;
    'blk_26: {
        if ops::i32_eq(l0, 1116315i32) != 0 {
            vm.set_mapped_i32(g_map, 2usize, 1i32)?;
            ops::i32_store(vm, 0, l1, 0u32, 14i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_27: {
        if ops::i32_eq(l0, 1116323i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 15i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_28: {
                'blk_29: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116324i32) != 0 {
                        break 'blk_28;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_29;
                    break 'blk_29;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116324i32, host)?;
            ops::i32_store(vm, 0, l1, 16u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_30: {
        if ops::i32_eq(l0, 1116325i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 16i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116326i32) != 0 {
                        break 'blk_31;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116326i32, host)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_33: {
        if ops::i32_eq(l0, 1116560i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 17i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_34: {
        if ops::i32_eq(l0, 1116561i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 18i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_35: {
        if ops::i32_eq(l0, 1116562i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 19i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 20u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_36: {
        if ops::i32_eq(l0, 1116563i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 20i32)?;
            return Ok(l1);
        }
    }
    'blk_37: {
        if ops::i32_eq(l0, 1116564i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 21i32)?;
            return Ok(l1);
        }
    }
    'blk_38: {
        if ops::i32_eq(l0, 1116565i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 22i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_39: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_40: {
        if ops::i32_eq(l0, 1116566i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 23i32)?;
            return Ok(l1);
        }
    }
    'blk_41: {
        if ops::i32_eq(l0, 1116567i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 24i32)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l0, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 25i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l0, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 26i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_44: {
        if ops::i32_or(ops::i32_eq(l0, 1116657i32), ops::i32_eq(l0, 1116696i32)) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 27i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_45: {
        if ops::i32_eq(l0, 1116653i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 28i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_46: {
        if ops::i32_eq(l0, 1116654i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 29i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f202c43059f0(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.deduct_1(host)?;
            return Ok(l1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_42a104acc417(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1116304i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l1, 8u32, l13)?;
    ops::i32_store(vm, 0, l1, 12u32, l14)?;
    ops::i32_store(vm, 0, l1, 16u32, l15)?;
    ops::i32_store(vm, 0, l1, 20u32, l16)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 1116306i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, l4)?;
            ops::i32_store(vm, 0, l1, 4u32, l5)?;
        } else {
            'blk_2: {
                if ops::i32_ne(l2, 1114428i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
            if ops::i32_ne(s_i32_0, 1116307i32) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116308i32) != 0 {
                        break 'blk_5;
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1116309i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    l3 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    ops::i32_store(vm, 0, l8, 8u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l8, 12u32, l3)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    ops::i32_store(vm, 0, l8, 16u32, s_i32_1)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            ops::i32_store(vm, 0, l8, 20u32, l3)?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 16u32)?;
                            ops::i32_store(vm, 0, l8, 24u32, s_i32_1)?;
                        } else {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
                            l3 = s_i32_0;
                            ops::i32_store(vm, 0, l8, 20u32, l3)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            ops::i32_store(vm, 0, l8, 24u32, s_i32_1)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l8, host)?;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1116308i32, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l2 = s_i32_0;
            if ops::i32_eq(l2, 1116305i32) != 0 {
                break 'blk_9;
            }
            'blk_11: {
                if ops::i32_eq(l2, 1116329i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, l0)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
                    l2 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eq(l2, 1114629i32) != 0 {
                            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
                        } else {
                            'blk_13: {
                                if ops::i32_ne(l2, 1114630i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    l3 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 8u32, l3)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    ops::i32_store(vm, 0, l9, 12u32, s_i32_1)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
                    l3 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 16u32, l3)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    ops::i32_store(vm, 0, l9, 20u32, s_i32_1)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_0;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
                            if ops::i32_eq(s_i32_0, 1116330i32) != 0 {
                                break 'blk_14;
                            }
                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l11, s_i32_1, host)?;
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, 1116330i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l11, host)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, l9, 24u32, l11)?;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, l9, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l14, l10, host)?;
                } else {
                    'blk_17: {
                        if ops::i32_or(ops::i32_eq(l2, 1116312i32), ops::i32_eq(l2, 1116311i32)) != 0 {
                            vm.set_mapped_i32(g_map, 3usize, 1i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store(vm, 0, l12, 0u32, ops::i32_eq(l2, 1116312i32))?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                            l3 = s_i32_0;
                            ops::i32_store(vm, 0, l12, 4u32, l3)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            ops::i32_store(vm, 0, l12, 8u32, s_i32_1)?;
                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
                            ops::i32_store(vm, 0, l12, 12u32, s_i32_1)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
                            l3 = s_i32_0;
                            ops::i32_store(vm, 0, l12, 16u32, l3)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            ops::i32_store(vm, 0, l12, 20u32, s_i32_1)?;
                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
                            ops::i32_store(vm, 0, l12, 24u32, s_i32_1)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l12, host)?;
                        } else {
                            'blk_18: {
                                if ops::i32_ne(l2, 1116315i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, s_i32_1, host)?;
                        }
                    }
                }
            }
            continue 'blk_10;
            break 'blk_10;
        }
    }
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_011102bec156(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l1, l3), 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_or(ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 97i32), ops::i32_le_u(l4, 122i32)), ops::i32_and(ops::i32_ge_u(l4, 65i32), ops::i32_le_u(l4, 90i32))), ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 48i32), ops::i32_le_u(l4, 57i32)), ops::i32_eq(l4, 95i32)));
            l5 = s_i32_0;
            s_i32_0 = l0;
            'blk_3: {
                if l5 != 0 {
                    s_i32_1 = l4;
                } else {
                    s_i32_1 = 95i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_fe7dfe4056d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    vm.deduct_1(host)?;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l1) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_and(255i32, ops::i32_shr_u(l2, ops::i32_shl(l3, 3i32))), host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_b33e5c55e33b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l1, 2i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 98i32, host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 3i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 2i32, 14453i32, host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_eq(l1, 4i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 3289961i32, host)?;
            return Ok(());
        }
    }
    'blk_4: {
        if ops::i32_eq(l1, 5i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 3289973i32, host)?;
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_eq(l1, 6i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 3421801i32, host)?;
            return Ok(());
        }
    }
    'blk_6: {
        if ops::i32_eq(l1, 7i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 3421813i32, host)?;
            return Ok(());
        }
    }
    'blk_7: {
        if ops::i32_eq(l1, 0i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 1684631414i32, host)?;
            return Ok(());
        }
    }
    'blk_8: {
        if ops::i32_eq(l1, 1i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 1702258030i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 114i32, host)?;
            return Ok(());
        }
    }
    'blk_9: {
        if ops::i32_eq(l1, 8i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 812676468i32, host)?;
            return Ok(());
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    'blk_10: {
        if ops::i32_eq(l3, 8i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 6238316i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_b33e5c55e33b(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_11: {
        if ops::i32_eq(l3, 9i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 812021090i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 95i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_b33e5c55e33b(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_12: {
        if ops::i32_eq(l3, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 7370100i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, host)?;
            l6 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l4) != 0 {
                        break 'blk_13;
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 95i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_shl(l6, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_b33e5c55e33b(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            return Ok(());
        }
    }
    'blk_15: {
        if ops::i32_eq(l3, 11i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            'blk_16: {
                if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 1851749491i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 2i32, 24435i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l8, 4u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 95i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l7, 20u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, s_i32_2, host)?;
                } else {
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 4i32, 1818195059i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, 3i32, 6251375i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l7, 20u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, s_i32_2, host)?;
                }
            }
            return Ok(());
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_1b5aea5d3300(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l0, l1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Ok(l3);
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_f650b1f6d5c0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l8, host)?;
            l9 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            s_i32_0 = ops::i32_or(ops::i32_eqz(l1), s_i32_1);
            s_i32_1 = ops::i32_load(vm, 0, l9, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l9, 20u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_1, s_i32_2, l2, l3, host)?;
            'blk_3: {
                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                    return Ok(l8);
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_2cefce4c8322(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l9, 4u32)?;
            s_i32_1 = ops::i32_or(ops::i32_eqz(l1), s_i32_2);
            s_i32_2 = ops::i32_load(vm, 0, l9, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l9, 12u32)?;
            s_i32_2 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_2, s_i32_3, l2, l3, host)?;
            'blk_4: {
                if ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), ops::i32_and(s_i32_1, s_i32_2)) != 0 {
                    return Ok(l8);
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_4aeecb0f84c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, l1, l2, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_s(l3, 0i32) != 0 {
            return Ok(l3);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 24u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    l9 = s_i32_0;
                    'blk_5: {
                        if ops::i32_lt_s(l9, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l8, 12u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l8, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l9, 1i32, s_i32_2, s_i32_3, host)?;
                        } else {
                            s_i32_2 = ops::i32_load(vm, 0, l8, 12u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l8, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l9, 1i32, s_i32_2, s_i32_3, host)?;
                        }
                    }
                    l3 = s_i32_0;
                    'blk_7: {
                        if ops::i32_ge_s(l3, 0i32) != 0 {
                            return Ok(l3);
                        }
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_f867762d3cbc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, l1, l2, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_s(l3, 0i32) != 0 {
            return Ok(l3);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l8, 12u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l8, 16u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, l1, l2, host)?;
            'blk_4: {
                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    l9 = s_i32_0;
                    'blk_5: {
                        if ops::i32_lt_s(l9, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l9, 1i32, l1, l2, host)?;
                    l3 = s_i32_0;
                    'blk_6: {
                        if ops::i32_ge_s(l3, 0i32) != 0 {
                            return Ok(l3);
                        }
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l0) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l9, 1i32, l1, l2, host)?;
            l3 = s_i32_0;
            'blk_9: {
                if ops::i32_ge_s(l3, 0i32) != 0 {
                    return Ok(l3);
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_2bdf5cb96add(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_le_u(l2, 7i32) != 0 {
            return Ok(l2);
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2bdf5cb96add(vm, dispatch, g_map, c_map, l0, s_i32_2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 9i32) != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2bdf5cb96add(vm, dispatch, g_map, c_map, l0, s_i32_2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 9i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            'blk_5: {
                if ops::i32_eqz(l3) != 0 {
                    return Ok(8i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_shl(l3, 2i32), host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l3) != 0 {
                        break 'blk_6;
                    }
                    s_i32_2 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l6, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_2bdf5cb96add(vm, dispatch, g_map, c_map, l0, s_i32_2, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, ops::i32_add(l5, ops::i32_shl(l6, 2i32)), 0u32, s_i32_1)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l5, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_8: {
        if ops::i32_eq(l2, 12i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, s_i32_2, host)?;
            l7 = s_i32_0;
            'blk_9: {
                if ops::i32_lt_s(l7, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_10: {
        if ops::i32_eq(l2, 13i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, s_i32_1, s_i32_2, host)?;
            l7 = s_i32_0;
            'blk_11: {
                if ops::i32_lt_s(l7, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
            return Ok(s_i32_0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_e1da158cf2f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_u(l0, 8i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_or(ops::i32_eq(l2, 8i32), ops::i32_eq(l2, 9i32)) != 0 {
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l3) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l5, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e1da158cf2f4(vm, dispatch, g_map, c_map, s_i32_0, host);
                    vm.exit_call();
                    __call_res?;
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            return Ok(());
        }
    }
    'blk_6: {
        if ops::i32_eq(l2, 11i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 36u32)?;
            l7 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l7, 2i32) != 0 {
                    return Ok(());
                }
            }
            'blk_8: {
                if ops::i32_eq(l7, 1i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l6, 36u32, 1i32)?;
            s_i32_0 = ops::i32_load(vm, 0, l6, 32u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 28u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l3) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l5, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e1da158cf2f4(vm, dispatch, g_map, c_map, s_i32_0, host);
                    vm.exit_call();
                    __call_res?;
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            ops::i32_store(vm, 0, l6, 36u32, 2i32)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_116df9730afc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_u(l0, 8i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 9i32) != 0 {
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_116df9730afc(vm, dispatch, g_map, c_map, s_i32_0, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l3) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l5, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_116df9730afc(vm, dispatch, g_map, c_map, s_i32_0, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_8: {
        if ops::i32_eq(l2, 11i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 40u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    return Ok(0i32);
                }
            }
            ops::i32_store(vm, 0, l6, 40u32, 1i32)?;
            s_i32_0 = ops::i32_load(vm, 0, l6, 32u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 28u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l3) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l5, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_116df9730afc(vm, dispatch, g_map, c_map, s_i32_0, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            ops::i32_store(vm, 0, l6, 40u32, 0i32)?;
                            return Ok(1i32);
                        }
                    }
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            ops::i32_store(vm, 0, l6, 40u32, 0i32)?;
            return Ok(0i32);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_660c8cd495e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_u(l0, 8i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            vm.enter_call()?;
            let __call_res = Self::f_660c8cd495e9(vm, dispatch, g_map, c_map, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 9i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_660c8cd495e9(vm, dispatch, g_map, c_map, s_i32_0, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_eq(l2, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l4) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_shl(l6, 2i32)), 0u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_660c8cd495e9(vm, dispatch, g_map, c_map, s_i32_0, host);
                    vm.exit_call();
                    __call_res?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_2aadef864745(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, 8i32) != 0 {
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_lt_u(l0, 8i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 2i32) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_4: {
        if ops::i32_eq(l2, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l4 = s_i32_0;
        } else {
            'blk_5: {
                if ops::i32_ne(l2, 11i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 32u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 28u32)?;
            l4 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_shl(l3, 4i32), host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    l8 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l8, l3) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_shl(l8, 2i32)), 0u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l11 = s_i32_0;
            l12 = ops::i32_sub(l10, 1i32);
            l13 = ops::i32_and(ops::i32_add(l7, l12), ops::i32_xor(l12, -1i32));
            l14 = ops::i32_add(l6, ops::i32_shl(l8, 4i32));
            ops::i32_store(vm, 0, l14, 0u32, l13)?;
            ops::i32_store(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l11)?;
            ops::i32_store(vm, 0, l14, 12u32, l9)?;
            l7 = ops::i32_add(l13, l10);
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l15 = ops::i32_and(ops::i32_add(l7, 3i32), -4i32);
    'blk_8: {
        if ops::i32_lt_u(l15, 4i32) != 0 {
            l15 = 4i32;
        }
    }
    ops::i32_store(vm, 0, l1, 12u32, 2i32)?;
    ops::i32_store(vm, 0, l1, 16u32, l15)?;
    ops::i32_store(vm, 0, l1, 20u32, l6)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_2a1d617e2b9b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l4 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    'blk_1: {
        if ops::i32_ne(l4, s_i32_1) != 0 {
            return Ok(0i32);
        }
    }
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    return Ok(0i32);
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_a331f6832599(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l4 = s_i32_0;
    'blk_1: {
        if l2 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, 1i32, l3, l4, host)?;
            'blk_2: {
                if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
                    return Ok(1i32);
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, l3, l4, host)?;
            'blk_3: {
                if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
                    return Ok(1i32);
                }
            }
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if l2 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, l3, l4, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, l3, l4, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        }
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 20u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_10;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l9, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    'blk_13: {
                        if l2 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, l3, l4, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, l3, l4, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        }
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_2c22d882ee5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l0 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l1 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, l0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_4: {
                if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                    l2 = ops::i32_add(l1, 1i32);
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l2, l0) != 0 {
                                break 'blk_5;
                            }
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l2, host)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l4, 0u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l4, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l2 = ops::i32_add(l2, 1i32);
                            continue 'blk_6;
                            break 'blk_6;
                        }
                    }
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l15, host)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    l19 = s_i32_0;
                    'blk_10: {
                        if ops::i32_or(ops::i32_lt_s(l19, 0i32), ops::i32_eq(l19, l1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, l18, host)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_12;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
            l8 = s_i32_0;
            l7 = ops::i32_add(l6, 1i32);
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l5) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 0u32)?;
                    'blk_16: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 20u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l9, 16u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l9, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, ops::i32_shl(l11, 2i32), host)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l11) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l13, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                    l14 = s_i32_0;
                    'blk_20: {
                        if ops::i32_or(ops::i32_eq(l14, 0i32), ops::i32_eq(l14, 1i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 2i32)), 0u32, l14)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            ops::i32_store(vm, 0, l8, 28u32, l12)?;
            ops::i32_store(vm, 0, l8, 32u32, l11)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l6 = 0i32;
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 32u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l11) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 2i32)), 0u32)?;
                    l14 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l14, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l14, host)?;
                    'blk_25: {
                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_22;
            break 'blk_22;
        }
    }
    l28 = 0i32;
    l1 = 0i32;
    'blk_26: {
        'blk_27: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, l0) != 0 {
                break 'blk_26;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 16u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l20, host)?;
            l21 = s_i32_0;
            l22 = 0i32;
            'blk_28: {
                'blk_29: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l22, l21) != 0 {
                        break 'blk_28;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l22, host)?;
                    l24 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, s_i32_1, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l26, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l26, host)?;
                    'blk_30: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l26, host)?;
                    l27 = s_i32_0;
                    'blk_31: {
                        if ops::i32_eqz(l27) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, l24, 28u32, l26)?;
                    l23 = 0i32;
                    'blk_32: {
                        'blk_33: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l23, l22) != 0 {
                                break 'blk_32;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l23, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 28u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l24, 16u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l24, 20u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l25, 16u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l25, 20u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                            'blk_34: {
                                if ops::i32_and(ops::i32_eq(s_i32_0, l26), s_i32_1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l23 = ops::i32_add(l23, 1i32);
                            continue 'blk_33;
                            break 'blk_33;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, 99i32, l28, host)?;
                    l29 = s_i32_0;
                    l28 = ops::i32_add(l28, 1i32);
                    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l29, s_i32_2, l27, host)?;
                    ops::i32_store(vm, 0, l24, 32u32, s_i32_1)?;
                    l22 = ops::i32_add(l22, 1i32);
                    continue 'blk_29;
                    break 'blk_29;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l30, host)?;
            l31 = s_i32_0;
            l32 = 0i32;
            'blk_35: {
                'blk_36: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l32, l31) != 0 {
                        break 'blk_35;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l32, host)?;
                    l34 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, s_i32_1, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l26, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l26, host)?;
                    'blk_37: {
                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, l34, 32u32, l26)?;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l36, host)?;
                    l37 = s_i32_0;
                    l38 = 0i32;
                    'blk_38: {
                        'blk_39: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l38, l37) != 0 {
                                break 'blk_38;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l36, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, s_i32_1, host)?;
                            l40 = s_i32_0;
                            dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l40, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l40, host)?;
                            'blk_40: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l40, host)?;
                            'blk_41: {
                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            ops::i32_store(vm, 0, l39, 12u32, l40)?;
                            l38 = ops::i32_add(l38, 1i32);
                            continue 'blk_39;
                            break 'blk_39;
                        }
                    }
                    l32 = ops::i32_add(l32, 1i32);
                    continue 'blk_36;
                    break 'blk_36;
                }
            }
            l32 = 0i32;
            'blk_42: {
                'blk_43: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l32, l31) != 0 {
                        break 'blk_42;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l32, host)?;
                    l34 = s_i32_0;
                    l41 = 0i32;
                    l33 = 0i32;
                    'blk_44: {
                        'blk_45: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l33, l31) != 0 {
                                break 'blk_44;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l33, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l34, 20u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l35, 16u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l35, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    l41 = ops::i32_add(l41, 1i32);
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l34, l35, host)?;
                                    'blk_47: {
                                        if ops::i32_and(ops::i32_ne(l32, l33), s_i32_1) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                }
                            }
                            l33 = ops::i32_add(l33, 1i32);
                            continue 'blk_45;
                            break 'blk_45;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 48i32, host)?;
                    l42 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 16usize, l42, 4i32, 1717529715i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 16usize, l42, 3i32, 7167854i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l42, l1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_48: {
                        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l42, 95i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l3, 4u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 19usize, l42, s_i32_1, s_i32_2, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l42, 95i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l34, 20u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 19usize, l42, s_i32_1, s_i32_2, host)?;
                    'blk_49: {
                        if ops::i32_gt_u(l41, 1i32) != 0 {
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 16usize, l42, 2i32, 24415i32, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l36, host)?;
                            l37 = s_i32_0;
                            'blk_50: {
                                if ops::i32_eqz(l37) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l42, 48i32, host)?;
                                } else {
                                    l38 = 0i32;
                                    'blk_51: {
                                        'blk_52: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l38, l37) != 0 {
                                                break 'blk_51;
                                            }
                                            'blk_53: {
                                                if ops::i32_gt_u(l38, 0i32) != 0 {
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 16usize, l42, 2i32, 24415i32, host)?;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l36, l38, host)?;
                                            l39 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l39, 12u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l42, s_i32_1, host)?;
                                            l38 = ops::i32_add(l38, 1i32);
                                            continue 'blk_52;
                                            break 'blk_52;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_1, s_i32_2, host)?;
                    ops::i32_store(vm, 0, l34, 36u32, s_i32_1)?;
                    l32 = ops::i32_add(l32, 1i32);
                    continue 'blk_43;
                    break 'blk_43;
                }
            }
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_27;
            break 'blk_27;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f10e8e8f4563(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 16u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
    l8 = s_i32_0;
    l11 = 0i32;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l7, l9, host)?;
            l10 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
            l12 = ops::i32_or(ops::i32_eqz(l1), s_i32_1);
            'blk_3: {
                if ops::i32_and(l12, ops::i32_gt_u(l2, 0i32)) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
                    'blk_4: {
                        if ops::i32_ne(s_i32_0, ops::i32_sub(l2, 1i32)) != 0 {
                            l12 = 0i32;
                        }
                    }
                }
            }
            'blk_5: {
                if l12 != 0 {
                    'blk_6: {
                        if l3 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l10, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_1, s_i32_2, l4, l5, host)?;
                            l12 = ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), s_i32_1);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l4, l5, host)?;
                            l12 = s_i32_0;
                        }
                    }
                }
            }
            'blk_7: {
                if l12 != 0 {
                    'blk_8: {
                        if l11 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l11 = l10;
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_67e2586dcb84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, l1, l2, l3, l4, host)?;
    l5 = s_i32_0;
    'blk_1: {
        if l5 != 0 {
            return Ok(l5);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l9, host)?;
            l10 = s_i32_0;
            'blk_4: {
                if l2 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l10, 16u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, l3, l4, host)?;
                    'blk_5: {
                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            l11 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, 1i32, l3, l4, host)?;
                            l12 = s_i32_0;
                            'blk_6: {
                                if l12 != 0 {
                                    'blk_7: {
                                        if ops::i32_and(l5, ops::i32_ne(l5, l12)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l5 = l12;
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 24u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, l3, l4, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            l11 = s_i32_0;
                            s_i32_3 = ops::i32_load(vm, 0, l10, 8u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l10, 12u32)?;
                            s_i32_5 = ops::i32_load(vm, 0, l10, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, s_i32_3, s_i32_4, s_i32_5, host)?;
                            l12 = s_i32_0;
                            'blk_9: {
                                if l12 != 0 {
                                    'blk_10: {
                                        if ops::i32_and(l5, ops::i32_ne(l5, l12)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l5 = l12;
                                }
                            }
                        }
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_11: {
        if ops::i32_and(l2, ops::i32_eqz(l5)) != 0 {
            l11 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l11, l0) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, 1i32, l3, l4, host)?;
                    l12 = s_i32_0;
                    'blk_14: {
                        if l12 != 0 {
                            'blk_15: {
                                if ops::i32_and(l5, ops::i32_ne(l5, l12)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l5 = l12;
                        }
                    }
                    l11 = ops::i32_add(l11, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
        }
    }
    'blk_16: {
        if ops::i32_eqz(l5) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_bb59402bccbb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, l1) != 0 {
            return Ok(0i32);
        }
    }
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_shl(l4, 2i32)), 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_and(ops::i32_ne(l5, 1i32), ops::i32_ne(l5, l6)) != 0 {
                    return Ok(0i32);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_b328a5b3de62(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 20u32)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l8, host)?;
    l9 = s_i32_0;
    l12 = 0i32;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l8, l10, host)?;
            l11 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
            l13 = ops::i32_or(ops::i32_eqz(l1), s_i32_1);
            'blk_3: {
                if l13 != 0 {
                    'blk_4: {
                        if l2 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_1, s_i32_2, l3, l4, host)?;
                            l13 = ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), s_i32_1);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l3, l4, host)?;
                            l13 = s_i32_0;
                        }
                    }
                }
            }
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l11, l5, l6, host)?;
            'blk_5: {
                if ops::i32_and(l13, s_i32_1) != 0 {
                    'blk_6: {
                        if l12 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l12 = l11;
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_2f2678237d53(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, l1, l2, l3, l4, l5, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if l6 != 0 {
            return Ok(l6);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l8, host)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l10, host)?;
            l11 = s_i32_0;
            'blk_4: {
                if l1 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l11, 16u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, s_i32_2, l2, l3, host)?;
                    'blk_5: {
                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, 1i32, l2, l3, l4, l5, host)?;
                            l13 = s_i32_0;
                            'blk_6: {
                                if l13 != 0 {
                                    'blk_7: {
                                        if ops::i32_and(l6, ops::i32_ne(l6, l13)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l6 = l13;
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 20u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 24u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, l2, l3, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            l12 = s_i32_0;
                            s_i32_2 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l11, 12u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l11, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, s_i32_2, s_i32_3, s_i32_4, l4, l5, host)?;
                            l13 = s_i32_0;
                            'blk_9: {
                                if l13 != 0 {
                                    'blk_10: {
                                        if ops::i32_and(l6, ops::i32_ne(l6, l13)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    l6 = l13;
                                }
                            }
                        }
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_11: {
        if ops::i32_and(l1, ops::i32_eqz(l6)) != 0 {
            l12 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l0) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, 1i32, l2, l3, l4, l5, host)?;
                    l13 = s_i32_0;
                    'blk_14: {
                        if l13 != 0 {
                            'blk_15: {
                                if ops::i32_and(l6, ops::i32_ne(l6, l13)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l6 = l13;
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
        }
    }
    'blk_16: {
        if ops::i32_eqz(l6) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_eea9c72e9bbf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 24i32, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    ops::i32_store(vm, 0, l1, 0u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
    ops::i32_store(vm, 0, l1, 8u32, l0)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 128i32, host)?;
    ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_68175a62c5a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l1)?;
    ops::i32_store(vm, 0, l5, 4u32, l2)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, l5, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, l3, host)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_1e3cab512a1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_1, host)?;
    l2 = ops::i32_add(s_i32_0, s_i32_1);
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, l1, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_b287ad8aff73(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, s_i32_0, ops::i32_add(1114759i32, l1), host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4b11a8dbace7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l3, ops::i32_add(1114759i32, l1), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l3, ops::i64_extend_i32_u(l2), host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_8460c144a146(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l3, ops::i32_add(1114759i32, l1), host)?;
    s_i32_0 = l3;
    'blk_1: {
        if l2 != 0 {
            s_i32_1 = l2;
        } else {
            s_i32_1 = 1114428i32;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_45b261bd149a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l4, ops::i32_add(1114759i32, l1), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l4, 0i64, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l4, ops::i64_extend_i32_u(l2), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l4, ops::i64_extend_i32_u(l3), host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6578888fa82d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l2, ops::i32_add(1114759i32, 65i32), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l2, ops::i64_extend_i32_s(l1), host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_04ab383a59ff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l2, ops::i32_add(1114759i32, 66i32), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l2, l1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_dd634da6a619(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l1, ops::i32_add(1115271i32, 10i32), host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l1, 0i64, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l1, 0i64, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d4c025762b43(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114382i32, host)?;
    'blk_1: {
        if ops::i32_gt_u(l2, 0i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, l1, l2, host)?;
        }
    }
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114383i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_1e5631983236(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l5, host)?;
    l8 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(64i32, s_i32_1), host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114372i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114374i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114392i32, host)?;
    'blk_1: {
        if l4 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, l4, host)?;
        } else {
            'blk_2: {
                if ops::i32_gt_u(l7, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114428i32, host)?;
                }
            }
        }
    }
    'blk_3: {
        if ops::i32_gt_u(l7, 0i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114422i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114387i32, host)?;
            l9 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l7) != 0 {
                        break 'blk_4;
                    }
                    'blk_6: {
                        if ops::i32_gt_u(l9, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114424i32, host)?;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l11 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l9, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l11, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l10, 0u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l10, 4u32)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114423i32, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114375i32, host)?;
    'blk_7: {
        if ops::i32_gt_u(l8, 0i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114422i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114677i32, host)?;
            l9 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_8;
                    }
                    'blk_10: {
                        if ops::i32_gt_u(l9, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114424i32, host)?;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l9, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114423i32, host)?;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l6, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l6, 4u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, s_i32_2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114373i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_0b53e33cb013(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 512i32, host)?;
    l0 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1116039i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114671i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114387i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114387i32, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, host)?;
            l4 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114626i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l4, 12u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l4, 0u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l4, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114424i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l4, 20u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114627i32, host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_3;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114626i32, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l5, 0u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l5, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, 0i32, 0i32, s_i32_3, s_i32_4, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114424i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l5, 12u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, s_i32_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114627i32, host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114672i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1116040i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_ed662a5eede2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 13i32, 8606207782455304031i64, 435727458911i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 13i32, 2228432i32, host)?;
            vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 14i32, 8606207782455304031i64, 127996156013663i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 14i32, 2228432i32, host)?;
            vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 11i32, 8606207782455304031i64, 7369567i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 11i32, 2228432i32, host)?;
            vm.set_mapped_i32(g_map, 3usize, s_i32_0)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 16i32, 7018986872935505759i64, 7526488527764680548i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, 16i32, host)?;
            vm.set_mapped_i32(g_map, 4usize, s_i32_0)?;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 11i32, 7597125479982915423i64, 6579572i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 11i32, 2228432i32, host)?;
            vm.set_mapped_i32(g_map, 6usize, s_i32_0)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, 9i32, 7597125479982915423i64, 116i64, host)?;
            l0 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, 9i32, host)?;
            vm.set_mapped_i32(g_map, 7usize, s_i32_0)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_fbe28c2a4ea2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 2228432i32, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, 5i32, 495623371106i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, 5i32, 2228432i32, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, 2228432i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, 2228432i32, host)?;
    l4 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 35i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 69i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l1, 4i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1, 65536i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 16i32, l0, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 34i32, l3, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 36i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, l3, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 36i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1, 65536i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 106i32, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 36i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 11i32, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 35i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 34i32, l3, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 106i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 34i32, l4, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 35i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 75i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l1, 4i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, 11i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, l4, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 36i32, s_i32_2, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1, 0i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l1, 54i32, 2i32, 0i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l1, 32i32, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 11usize, s_i32_0, l5, s_i32_2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_3df5410cdbc6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, s_i32_2, 0i32, 0i32, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_0d0ddbfe6d4f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 2i32, l1, s_i32_3, 0i32, host)?;
            return Ok(s_i32_0);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 3i32, l1, 1116688i32, 1114387i32, host)?;
            return Ok(s_i32_0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_d6fb1459d2b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l1, 1i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 45i32, 0i32, l3, host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 4i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 40i32, l2, l3, host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_eq(l1, 8i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 41i32, l2, l3, host)?;
            return Ok(());
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_6377459a1ca7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l1, 1i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 58i32, 0i32, l3, host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 4i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 54i32, l2, l3, host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_eq(l1, 8i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 55i32, l2, l3, host)?;
            return Ok(());
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_e4dea9909520(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 1116647i32, l1, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, 16i32, s_i32_2, host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i32_eq(l1, 8i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 26i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 26i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 1i32, host)?;
            return Ok(());
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    'blk_4: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, 1116647i32, 2i32, 1116688i32, s_i32_5, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, 16i32, s_i32_2, host)?;
                    return Ok(());
                }
            }
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, 16i32, s_i32_2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_2316442e919c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    'blk_2: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            return Ok(ops::i32_sub(s_i32_0, 1i32));
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 101i32, l0, host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l1, 24u32, ops::i32_add(l3, 1i32))?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 2228432i32, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, 1i32, 97i64, 0i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, 1i32, 98i64, 0i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l6, 1i32, 2228432i32, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l7, 1i32, 2228432i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 0i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 70i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 4i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 15i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_3: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l8, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, 2228432i32, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, 2228432i32, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, 2228432i32, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, 2228432i32, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l5, 40i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 34i32, l11, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l5, 40i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 70i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 69i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 4i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 15i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l5, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 33i32, l12, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l5, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 33i32, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 33i32, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 3i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 79i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 13i32, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l12, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 108i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l5, l9, l10, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l13, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 108i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l5, l9, l10, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l5, l8, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 69i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 4i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 15i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 33i32, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 12i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
        } else {
            dispatch.call_p_i32_ret_void(vm, c_map, 17usize, l0, host)?;
            'blk_4: {
                if ops::i32_eq(l2, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l15) != 0 {
                        break 'blk_5;
                    }
                    l18 = ops::i32_add(l16, ops::i32_shl(l17, 4i32));
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 0i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l18, 8u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l18, 0u32)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 32i32, 1i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l18, 8u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l18, 0u32)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 15usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 12u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l5, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 69i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, l5, 4i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 15i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, 11i32, host)?;
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l5, 1i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l5, host)?;
    l19 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 19usize, l3, l19, s_i32_2, host)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_362b724754ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, ops::i32_add(l0, 1i32))?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_28a69e9e59e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l4;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l5) != 0 {
                break 'blk_1;
            }
            l5 = ops::i32_sub(l5, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l9) != 0 {
                        break 'blk_3;
                    }
                    l9 = ops::i32_sub(l9, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l1, l2, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            return Ok(l10);
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_6603129d973c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    l4 = s_i32_0;
    l5 = l4;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l5) != 0 {
                break 'blk_1;
            }
            l5 = ops::i32_sub(l5, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l7, host)?;
            l8 = s_i32_0;
            l9 = l8;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l9) != 0 {
                        break 'blk_3;
                    }
                    l9 = ops::i32_sub(l9, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l9, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l1, l2, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            return Ok(l10);
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_d1bc781a1309(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_a76e9b576c20(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, l1)?;
    ops::i32_store(vm, 0, l3, 4u32, l2)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, l3, host)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_37f7c6665108(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(16i32, ops::i32_shl(l2, 2i32)), host)?;
    l1 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, s_i32_1, host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_0ea98a1121d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l4, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                        }
                    }
                }
            }
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_eq(l4, 13i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_7: {
        if ops::i32_eq(l4, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            return Ok(());
        }
    }
    'blk_11: {
        if ops::i32_or(ops::i32_eq(l4, 4i32), ops::i32_eq(l4, 6i32)) != 0 {
            'blk_12: {
                if ops::i32_eq(l4, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                }
            }
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            return Ok(());
        }
    }
    'blk_15: {
        if ops::i32_eq(l4, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            return Ok(());
        }
    }
    'blk_18: {
        if ops::i32_eq(l4, 16i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_21: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 8u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l8, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, l8, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(());
        }
    }
    'blk_22: {
        if ops::i32_eq(l4, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l15, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l10, s_i32_1, s_i32_2, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l10, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_25: {
        if ops::i32_eq(l4, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_26: {
        if ops::i32_or(ops::i32_eq(l4, 7i32), ops::i32_or(ops::i32_eq(l4, 28i32), ops::i32_eq(l4, 29i32))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l4, 9i32), ops::i32_eq(l4, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_28: {
        if ops::i32_eq(l4, 22i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_29: {
        if ops::i32_eq(l4, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_30: {
        if ops::i32_eq(l4, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    vm.deduct_1(host)?;
    'blk_31: {
        if ops::i32_eq(l4, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_32: {
        if ops::i32_eq(l4, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_33: {
        if ops::i32_eq(l4, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_0ea98a1121d7(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e90ad3b42ae0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 16i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_7: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Ok(0i32);
                                }
                            }
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, l7, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_11: {
        if ops::i32_eq(l3, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l9, host)?;
            l10 = s_i32_0;
            l6 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l10) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l6, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            return Ok(0i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_15: {
        if ops::i32_eq(l3, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_16: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_18: {
        if ops::i32_or(ops::i32_eq(l3, 15i32), ops::i32_eq(l3, 6i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_22: {
        if ops::i32_or(ops::i32_eq(l3, 4i32), ops::i32_eq(l3, 5i32)) != 0 {
            'blk_23: {
                if ops::i32_eq(l3, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                }
            }
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_24;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l3, 7i32), ops::i32_or(ops::i32_eq(l3, 28i32), ops::i32_or(ops::i32_eq(l3, 29i32), ops::i32_eq(l3, 22i32)))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_28: {
        if ops::i32_or(ops::i32_eq(l3, 9i32), ops::i32_eq(l3, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_29: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_30: {
        if ops::i32_eq(l3, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_31: {
        if ops::i32_eq(l3, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    'blk_33: {
        if ops::i32_eq(l3, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            vm.deduct_1(host)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_e90ad3b42ae0(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_8e46b6a222d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l6 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l6, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 24u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
            l16 = s_i32_0;
            l9 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l16) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l15, l9, host)?;
                    l17 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l17, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l13, s_i32_1, s_i32_2, host)?;
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 28u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, l13, l5, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l18, host)?;
            l19 = s_i32_0;
            l9 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l19) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l18, l9, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
                    l21 = s_i32_0;
                    l10 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l10, l21) != 0 {
                                break 'blk_7;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l10, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l22, 0u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l22, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l10, host)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l23, host)?;
                                    l24 = s_i32_0;
                                    l10 = 0i32;
                                    'blk_10: {
                                        'blk_11: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l10, l24) != 0 {
                                                break 'blk_10;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l23, l10, host)?;
                                            l25 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l25, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l13, s_i32_1, s_i32_2, host)?;
                                            'blk_12: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, s_i32_2, host)?;
                                                }
                                            }
                                            l10 = ops::i32_add(l10, 1i32);
                                            continue 'blk_11;
                                            break 'blk_11;
                                        }
                                    }
                                    break 'blk_7;
                                }
                            }
                            l10 = ops::i32_add(l10, 1i32);
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l20, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, s_i32_1, s_i32_2, host)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        if l26 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 20u32)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l27, host)?;
                            l24 = s_i32_0;
                            l10 = 0i32;
                            'blk_14: {
                                'blk_15: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l10, l24) != 0 {
                                        break 'blk_14;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l27, l10, host)?;
                                    l28 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l28, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l13, s_i32_1, s_i32_2, host)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l28, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, s_i32_2, host)?;
                                        }
                                    }
                                    l10 = ops::i32_add(l10, 1i32);
                                    continue 'blk_15;
                                    break 'blk_15;
                                }
                            }
                        }
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            return Ok(());
        }
    }
    'blk_17: {
        if ops::i32_eq(l6, 16i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l9, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_20: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l11, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l12, l3, l4, l5, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l11, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l12, s_i32_1, s_i32_2, host)?;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, l11, l12, l3, l4, l5, host);
                            vm.exit_call();
                            __call_res?;
                        }
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            return Ok(());
        }
    }
    'blk_21: {
        if ops::i32_eq(l6, 19i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l12, s_i32_1, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l12, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_22: {
        if ops::i32_or(ops::i32_eq(l6, 15i32), ops::i32_eq(l6, 6i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_23;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l9, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
                    vm.exit_call();
                    __call_res?;
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            return Ok(());
        }
    }
    'blk_25: {
        if ops::i32_or(ops::i32_eq(l6, 4i32), ops::i32_eq(l6, 5i32)) != 0 {
            'blk_26: {
                if ops::i32_eq(l6, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                }
            }
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_27: {
                'blk_28: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_27;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l9, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
                    vm.exit_call();
                    __call_res?;
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_28;
                    break 'blk_28;
                }
            }
            return Ok(());
        }
    }
    'blk_29: {
        if ops::i32_or(ops::i32_eq(l6, 11i32), ops::i32_or(ops::i32_eq(l6, 12i32), ops::i32_eq(l6, 13i32))) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_30: {
        if ops::i32_or(ops::i32_eq(l6, 7i32), ops::i32_or(ops::i32_eq(l6, 28i32), ops::i32_or(ops::i32_eq(l6, 29i32), ops::i32_eq(l6, 22i32)))) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_31: {
        if ops::i32_or(ops::i32_eq(l6, 9i32), ops::i32_eq(l6, 25i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_32: {
        if ops::i32_eq(l6, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_33: {
        if ops::i32_eq(l6, 18i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_34: {
        if ops::i32_eq(l6, 26i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    vm.deduct_1(host)?;
    'blk_35: {
        if ops::i32_eq(l6, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_36: {
        if ops::i32_eq(l6, 27i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_8e46b6a222d4(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, l3, l4, l5, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d537e25e1182(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 1i32) != 0 {
            return Ok(2i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 3i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, 3i32, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 4i32) != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_5: {
        if ops::i32_eq(l2, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            'blk_6: {
                if ops::i32_eqz(l5) != 0 {
                    return Ok(8i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_shl(l5, 2i32), host)?;
            l7 = s_i32_0;
            l6 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_7;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l7, ops::i32_shl(l6, 2i32)), 0u32, l8)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l7, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_10: {
        if ops::i32_eq(l2, 6i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_11;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_13: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l3, s_i32_1, s_i32_2, host)?;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, s_i32_1, s_i32_2, host)?;
                }
            }
            l9 = s_i32_0;
            'blk_15: {
                if ops::i32_lt_s(l9, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_16: {
        if ops::i32_eq(l2, 7i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l10 = s_i32_0;
            'blk_17: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l10, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_19: {
                if ops::i32_ge_u(l13, l5) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 20u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 4i32)), 12u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_20: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l10 = s_i32_0;
            'blk_21: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            return Ok(l10);
        }
    }
    'blk_23: {
        if ops::i32_eq(l2, 9i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_24: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 9i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_25: {
        if ops::i32_eq(l2, 10i32) != 0 {
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                    l15 = ops::i32_add(1i32, s_i32_1);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, s_i32_2, host)?;
                    l14 = s_i32_0;
                    'blk_28: {
                        if l14 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l14, 16u32)?;
                            'blk_29: {
                                if ops::i32_and(l15, ops::i32_ne(ops::i32_sub(l15, 1i32), s_i32_2)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l14, 16u32)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, l15, s_i32_2, s_i32_3, s_i32_4, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 28u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_30: {
        if ops::i32_eq(l2, 11i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_32: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                }
            }
            return Ok(0i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_33: {
        if ops::i32_or(ops::i32_eq(l2, 12i32), ops::i32_eq(l2, 13i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_34: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            return Ok(0i32);
        }
    }
    'blk_35: {
        if ops::i32_or(ops::i32_eq(l2, 14i32), ops::i32_eq(l2, 24i32)) != 0 {
            return Ok(0i32);
        }
    }
    'blk_36: {
        if ops::i32_or(ops::i32_eq(l2, 18i32), ops::i32_eq(l2, 19i32)) != 0 {
            return Ok(0i32);
        }
    }
    'blk_37: {
        if ops::i32_or(ops::i32_or(ops::i32_eq(l2, 20i32), ops::i32_eq(l2, 21i32)), ops::i32_or(ops::i32_eq(l2, 22i32), ops::i32_eq(l2, 23i32))) != 0 {
            return Ok(1i32);
        }
    }
    'blk_38: {
        if ops::i32_eq(l2, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(4i32, ops::i32_shl(l5, 2i32)), host)?;
            l7 = s_i32_0;
            l6 = 0i32;
            'blk_39: {
                'blk_40: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_39;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    'blk_41: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l7, ops::i32_shl(l6, 2i32)), 0u32, l8)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_40;
                    break 'blk_40;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, s_i32_1, s_i32_2, host)?;
                    l17 = s_i32_0;
                    'blk_43: {
                        if l17 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l17, 16u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l18, l5, l7, host)?;
                            'blk_44: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, s_i32_1, s_i32_2, s_i32_3, l5, l7, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_45: {
        if ops::i32_eq(l2, 16i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            'blk_46: {
                if ops::i32_eqz(l5) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l21)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
            ops::i32_store(vm, 0, l20, 4u32, s_i32_1)?;
            l6 = 0i32;
            'blk_47: {
                'blk_48: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_47;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    'blk_49: {
                        if ops::i32_eq(s_i32_0, 14i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                            l18 = s_i32_0;
                            s_i32_2 = ops::i32_load(vm, 0, l18, 12u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                            ops::i32_store(vm, 0, l18, 32u32, s_i32_1)?;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 24u32)?;
                            l11 = s_i32_0;
                            l13 = 0i32;
                            'blk_50: {
                                'blk_51: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_50;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l13, host)?;
                                    l14 = s_i32_0;
                                    s_i32_2 = ops::i32_load(vm, 0, l14, 0u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                                    ops::i32_store(vm, 0, l14, 12u32, s_i32_1)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_51;
                                    break 'blk_51;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l17 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 16u32)?;
                            ops::i32_store(vm, 0, l17, 0u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 20u32)?;
                            ops::i32_store(vm, 0, l17, 4u32, s_i32_1)?;
                            ops::i32_store(vm, 0, l17, 16u32, l18)?;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, s_i32_0, l17, host)?;
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_48;
                    break 'blk_48;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l19, l20, host)?;
            l8 = 0i32;
            l6 = 0i32;
            'blk_52: {
                'blk_53: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_52;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    l22 = s_i32_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, l22, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                    'blk_54: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l14 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
                            ops::i32_store(vm, 0, l14, 0u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 12u32)?;
                            ops::i32_store(vm, 0, l14, 4u32, s_i32_1)?;
                            s_i32_2 = ops::i32_load(vm, 0, l22, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                            ops::i32_store(vm, 0, l14, 16u32, s_i32_1)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l21, l14, host)?;
                        }
                    }
                    'blk_55: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                            ops::i32_store(vm, 0, l19, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_53;
                    break 'blk_53;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
            ops::i32_store(vm, 0, l19, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            return Ok(l8);
        }
    }
    'blk_56: {
        if ops::i32_eq(l2, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_57: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l25 = s_i32_0;
            'blk_58: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(l25);
                }
            }
            'blk_59: {
                if ops::i32_eq(l25, 1i32) != 0 {
                    return Ok(l24);
                }
            }
            'blk_60: {
                if ops::i32_ne(l24, l25) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Ok(l24);
        }
    }
    'blk_61: {
        if ops::i32_eq(l2, 25i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_62: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_63: {
                if ops::i32_eq(l23, 1116644i32) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_64: {
                if ops::i32_and(ops::i32_ge_u(l23, 1116641i32), ops::i32_le_u(l23, 1116643i32)) != 0 {
                    return Ok(5i32);
                }
            }
            'blk_65: {
                if ops::i32_eq(l23, 1116655i32) != 0 {
                    return Ok(7i32);
                }
            }
            'blk_66: {
                if ops::i32_eq(l23, 1116697i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
                    vm.deduct_1(host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_67: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, s_i32_1, host)?;
                    return Ok(s_i32_0);
                }
            }
            return Ok(l24);
        }
    }
    vm.deduct_1(host)?;
    'blk_68: {
        if ops::i32_eq(l2, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_69: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l25 = s_i32_0;
            'blk_70: {
                if ops::i32_and(ops::i32_eq(l25, 1i32), ops::i32_and(ops::i32_ne(l23, 1116645i32), ops::i32_ne(l23, 1116646i32))) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_71: {
                if ops::i32_and(ops::i32_ge_u(l23, 1116645i32), ops::i32_le_u(l23, 1116652i32)) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_72: {
                if ops::i32_eq(l23, 1116656i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_73: {
                if ops::i32_eq(l23, 1116693i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 9i32, l24, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_74: {
                if ops::i32_or(ops::i32_eq(l23, 1116694i32), ops::i32_eq(l23, 1116695i32)) != 0 {
                    return Ok(0i32);
                }
            }
            return Ok(l24);
        }
    }
    'blk_75: {
        if ops::i32_eq(l2, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_76: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_77: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_78: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_79: {
                if ops::i32_eq(l23, 1116696i32) != 0 {
                    return Ok(0i32);
                }
            }
            return Ok(l24);
        }
    }
    'blk_80: {
        if ops::i32_or(ops::i32_eq(l2, 28i32), ops::i32_eq(l2, 29i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_d537e25e1182(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_81: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_a9ad1d6e0773(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
        }
    }
    l2 = s_i32_0;
    'blk_3: {
        if ops::i32_ge_s(l2, 0i32) != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 0usize, l1, 32i32, l2, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 0usize, l1, 36i32, s_i32_2, host)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d2c9e892a39b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, 32i32, l3, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l2, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 69i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l2, 4i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 11i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, 32i32, l3, host)?;
            'blk_2: {
                if ops::i32_eq(l5, 2228434i32) != 0 {
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l2, 41i32, 3i32, 8i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l2, 40i32, 2i32, 8i32, host)?;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_ge_s(l6, 0i32) != 0 {
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, 32i32, l6, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 69i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l2, 4i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 11i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l2, 32i32, l3, host)?;
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_c2993c3ab370(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 32i32, l1, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 32i32, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 2228434i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, 55i32, 3i32, 8i32, host)?;
        } else {
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, 54i32, 2i32, 8i32, host)?;
        }
    }
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 0usize, l0, 32i32, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, 54i32, 2i32, 0i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_91b951481d84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 0usize, l1, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 16u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, 2228432i32, host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l4, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, 16i32, l6, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, 33i32, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            l10 = ops::i32_add(l5, ops::i32_shl(l9, 4i32));
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, 32i32, l7, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, 32i32, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l10, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l10, 0u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, s_i32_2, s_i32_3, host)?;
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, 32i32, l7, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_a9d342bdedeb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l3) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 14i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
                    l37 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 4usize, l37, host)?;
                    ops::i32_store(vm, 0, l16, 32u32, l37)?;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 24u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l18, host)?;
                    l19 = s_i32_0;
                    l7 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l7, l19) != 0 {
                                break 'blk_6;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l18, l7, host)?;
                            l20 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
                            l37 = s_i32_0;
                            dispatch.call_p_i32_ret_void(vm, c_map, 4usize, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l37, host)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            ops::i32_store(vm, 0, l20, 12u32, l37)?;
                            l7 = ops::i32_add(l7, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l16, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l16, 20u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l13, s_i32_1, s_i32_2, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l16, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l16, 20u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l13, s_i32_1, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l11, l16, host)?;
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l11, host)?;
    l12 = s_i32_0;
    l6 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l12) != 0 {
                break 'blk_10;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l6, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 24u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l18, host)?;
            l19 = s_i32_0;
            l7 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l19) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l18, l7, host)?;
                    l20 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l20, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, s_i32_1, s_i32_2, host)?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 28u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, l17, l21, l22, host)?;
            l7 = 0i32;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l22, host)?;
                    if ops::i32_ge_u(l7, s_i32_1) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l22, l7, host)?;
                    l23 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l23, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l23, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l13, s_i32_1, s_i32_2, host)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l23, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l23, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, s_i32_2, host)?;
                            l24 = s_i32_0;
                            'blk_17: {
                                if l24 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
                                    l25 = s_i32_0;
                                    l8 = 0i32;
                                    'blk_18: {
                                        'blk_19: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l25, host)?;
                                            if ops::i32_ge_u(l8, s_i32_1) != 0 {
                                                break 'blk_18;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l25, l8, host)?;
                                            l26 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l17, s_i32_1, s_i32_2, host)?;
                                            'blk_20: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l21, s_i32_1, s_i32_2, host)?;
                                                }
                                            }
                                            l8 = ops::i32_add(l8, 1i32);
                                            continue 'blk_19;
                                            break 'blk_19;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l14, l21, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l22, host)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            l27 = 0i32;
            l6 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l12) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l15, l6, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l6, host)?;
                    l28 = s_i32_0;
                    l7 = 0i32;
                    'blk_25: {
                        'blk_26: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l22, host)?;
                            if ops::i32_ge_u(l7, s_i32_1) != 0 {
                                break 'blk_25;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l22, l7, host)?;
                            l23 = s_i32_0;
                            l8 = 0i32;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l8, l12) != 0 {
                                        break 'blk_27;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l8, host)?;
                                    l30 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l30, 0u32)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l30, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l8, host)?;
                                            l29 = s_i32_0;
                                            l19 = 0i32;
                                            'blk_30: {
                                                'blk_31: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l29, host)?;
                                                    if ops::i32_ge_u(l19, s_i32_1) != 0 {
                                                        break 'blk_30;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l29, l19, host)?;
                                                    l20 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l20, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l28, s_i32_1, s_i32_2, host)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            l27 = 1i32;
                                                        }
                                                    }
                                                    l19 = ops::i32_add(l19, 1i32);
                                                    continue 'blk_31;
                                                    break 'blk_31;
                                                }
                                            }
                                        }
                                    }
                                    l8 = ops::i32_add(l8, 1i32);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                            l7 = ops::i32_add(l7, 1i32);
                            continue 'blk_26;
                            break 'blk_26;
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            if ops::i32_eqz(l27) != 0 {
                break 'blk_21;
            }
            continue 'blk_22;
            break 'blk_22;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l31 = s_i32_0;
    l6 = 0i32;
    'blk_33: {
        'blk_34: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l12) != 0 {
                break 'blk_33;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l6, host)?;
            l28 = s_i32_0;
            l7 = 0i32;
            'blk_35: {
                'blk_36: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l28, host)?;
                    if ops::i32_ge_u(l7, s_i32_1) != 0 {
                        break 'blk_35;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l28, l7, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l30, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l31, s_i32_1, s_i32_2, host)?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_36;
                    break 'blk_36;
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_34;
            break 'blk_34;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    l6 = 0i32;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l3) != 0 {
                break 'blk_37;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            'blk_39: {
                if ops::i32_ne(s_i32_0, 14i32) != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l9, l17, l13, l14, l31, host)?;
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, l33)?;
    ops::i32_store(vm, 0, l32, 4u32, l34)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    l6 = 0i32;
    'blk_40: {
        'blk_41: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l3) != 0 {
                break 'blk_40;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l10 = s_i32_0;
            'blk_42: {
                if ops::i32_or(ops::i32_eq(l10, 11i32), ops::i32_eq(l10, 12i32)) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, l35, l36, host)?;
                    'blk_43: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l31, l35, l36, host)?;
                    'blk_44: {
                        if ops::i32_and(ops::i32_eq(l10, 11i32), s_i32_1) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l9, 16u32)?;
                            l38 = ops::i32_eqz(s_i32_0);
                            'blk_45: {
                                if ops::i32_eqz(l38) != 0 {
                                    l7 = ops::i32_add(l6, 1i32);
                                    'blk_46: {
                                        'blk_47: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l7, l3) != 0 {
                                                break 'blk_46;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l7, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l35, l36, host)?;
                                            'blk_48: {
                                                if s_i32_0 != 0 {
                                                    l38 = 1i32;
                                                    break 'blk_46;
                                                }
                                            }
                                            l7 = ops::i32_add(l7, 1i32);
                                            continue 'blk_47;
                                            break 'blk_47;
                                        }
                                    }
                                }
                            }
                            'blk_49: {
                                if l38 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
                                    l37 = s_i32_0;
                                    dispatch.call_p_i32_ret_void(vm, c_map, 4usize, l37, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l37, host)?;
                                    'blk_50: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l5, 2228432i32, host)?;
                                    l39 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l5, 16i32, host)?;
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l5, 16i32, s_i32_2, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l5, 33i32, l39, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 32i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, l35)?;
                                    ops::i32_store(vm, 0, l40, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l40, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                                    ops::i32_store(vm, 0, l40, 16u32, l37)?;
                                    ops::i32_store(vm, 0, l40, 20u32, 1i32)?;
                                    ops::i32_store(vm, 0, l40, 24u32, -1i32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l33, l40, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_41;
            break 'blk_41;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_0;
    'blk_51: {
        if ops::i32_gt_u(l12, 0i32) != 0 {
            l6 = 0i32;
            'blk_52: {
                'blk_53: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l3) != 0 {
                        break 'blk_52;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l10 = s_i32_0;
                    'blk_54: {
                        if ops::i32_or(ops::i32_eq(l10, 11i32), ops::i32_eq(l10, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l41, l35, l36, host)?;
                            'blk_55: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
                                    l37 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l42, l37, host)?;
                                    l38 = 0i32;
                                    l7 = 0i32;
                                    'blk_56: {
                                        'blk_57: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l33, host)?;
                                            if ops::i32_ge_u(l7, s_i32_1) != 0 {
                                                break 'blk_56;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l33, l7, host)?;
                                            l40 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, l35, l36, host)?;
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    l38 = 1i32;
                                                    break 'blk_56;
                                                }
                                            }
                                            l7 = ops::i32_add(l7, 1i32);
                                            continue 'blk_57;
                                            break 'blk_57;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l43, l38, host)?;
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_53;
                    break 'blk_53;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l44, host)?;
            l45 = s_i32_0;
            l6 = l45;
            'blk_59: {
                'blk_60: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l6) != 0 {
                        break 'blk_59;
                    }
                    l6 = ops::i32_sub(l6, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l44, l6, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l47, host)?;
                    l7 = s_i32_0;
                    'blk_61: {
                        'blk_62: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(l7) != 0 {
                                break 'blk_61;
                            }
                            l7 = ops::i32_sub(l7, 1i32);
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l47, l7, host)?;
                            l40 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l40, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l41, s_i32_1, s_i32_2, host)?;
                            'blk_63: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 16u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l42, s_i32_1, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l43, s_i32_1, host)?;
                                }
                            }
                            continue 'blk_62;
                            break 'blk_62;
                        }
                    }
                    continue 'blk_60;
                    break 'blk_60;
                }
            }
            l6 = 0i32;
            'blk_64: {
                'blk_65: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l12) != 0 {
                        break 'blk_64;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l6, host)?;
                    l16 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, 110i32, s_i32_1, host)?;
                    l48 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l48, s_i32_1, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l6, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_0;
                    l7 = 0i32;
                    'blk_66: {
                        'blk_67: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l28, host)?;
                            if ops::i32_ge_u(l7, s_i32_1) != 0 {
                                break 'blk_66;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l28, l7, host)?;
                            l30 = s_i32_0;
                            l8 = 0i32;
                            'blk_68: {
                                'blk_69: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l41, host)?;
                                    if ops::i32_ge_u(l8, s_i32_1) != 0 {
                                        break 'blk_68;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l41, l8, host)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l23, 0u32)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l23, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                                    'blk_70: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l42, l8, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, s_i32_0, host)?;
                                            'blk_71: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                            l26 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                                            ops::i32_store(vm, 0, l26, 0u32, s_i32_1)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
                                            ops::i32_store(vm, 0, l26, 4u32, s_i32_1)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l42, l8, host)?;
                                            ops::i32_store(vm, 0, l26, 8u32, s_i32_1)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l43, l8, host)?;
                                            ops::i32_store(vm, 0, l26, 12u32, s_i32_1)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l50, l26, host)?;
                                            break 'blk_68;
                                        }
                                    }
                                    l8 = ops::i32_add(l8, 1i32);
                                    continue 'blk_69;
                                    break 'blk_69;
                                }
                            }
                            l7 = ops::i32_add(l7, 1i32);
                            continue 'blk_67;
                            break 'blk_67;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 32i32, host)?;
                    l51 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 16u32)?;
                    ops::i32_store(vm, 0, l51, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 20u32)?;
                    ops::i32_store(vm, 0, l51, 4u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l51, 8u32, l49)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    ops::i32_store(vm, 0, l51, 12u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l51, 16u32, l16)?;
                    ops::i32_store(vm, 0, l51, 20u32, l50)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l34, l51, host)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_65;
                    break 'blk_65;
                }
            }
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l44 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l44, l32, host)?;
    'blk_72: {
        if ops::i32_gt_u(l12, 0i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_shl(l45, 2i32), host)?;
            l52 = s_i32_0;
            l6 = 0i32;
            'blk_73: {
                'blk_74: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l45) != 0 {
                        break 'blk_73;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l44, l6, host)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                    l53 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    ops::i32_store(vm, 0, l53, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
                    ops::i32_store(vm, 0, l53, 4u32, s_i32_1)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l52, l53, host)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_74;
                    break 'blk_74;
                }
            }
            l6 = 0i32;
            'blk_75: {
                'blk_76: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l12) != 0 {
                        break 'blk_75;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l34, l6, host)?;
                    l51 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l51, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l51, 16u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l51, 20u32)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 21usize, l4, s_i32_1, s_i32_2, 1i32, s_i32_4, l52, host)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_76;
                    break 'blk_76;
                }
            }
        }
    }
    l54 = 0i32;
    l6 = 0i32;
    'blk_77: {
        'blk_78: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l3) != 0 {
                break 'blk_77;
            }
            l55 = ops::i32_eq(ops::i32_add(l6, 1i32), l3);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l6, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l0, l9, ops::i32_and(l2, l55), host)?;
            l37 = s_i32_0;
            'blk_79: {
                if ops::i32_eq(l37, 1i32) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                    ops::i32_store(vm, 0, l44, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
                    return Ok(1i32);
                }
            }
            'blk_80: {
                if l55 != 0 {
                    l54 = l37;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l37, host)?;
                    'blk_81: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l5, 26i32, host)?;
                        }
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_78;
            break 'blk_78;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
    ops::i32_store(vm, 0, l44, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_6cc566848717(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l5 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l3, 1i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, s_i32_1, host)?;
            return Ok(2i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l3, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 2228434i32) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l1, 24u32)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l5, s_i64_1, host)?;
                } else {
                    s_i64_1 = ops::i64_load(vm, 0, l1, 24u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_wrap_i64(s_i64_1), host)?;
                }
            }
            return Ok(l14);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 3i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_add(16i32, l8), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 16i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 12i32, host)?;
            l10 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_gt_u(ops::i32_add(l10, 8i32), l8) != 0 {
                        break 'blk_5;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, ops::i32_add(l7, l10), 0u32)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l5, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 55i32, 0i32, ops::i32_add(16i32, l10), host)?;
                    l10 = ops::i32_add(l10, 8i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l8) != 0 {
                        break 'blk_7;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l7, l10), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 58i32, 0i32, ops::i32_add(16i32, l10), host)?;
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, 3i32, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_9: {
        if ops::i32_eq(l3, 4i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_11: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_add(16i32, ops::i32_shl(l12, 2i32)), host)?;
            l17 = s_i32_0;
            l13 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_12;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_15: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_add(16i32, ops::i32_mul(l12, l20)), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 16i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 12i32, host)?;
            l13 = 0i32;
            vm.deduct_1(host)?;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_16;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l5, l20, l21, ops::i32_add(16i32, ops::i32_mul(l13, l20)), host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l14, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_18: {
        if ops::i32_eq(l3, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            'blk_19: {
                if ops::i32_eqz(l12) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
                    return Ok(8i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_shl(l12, 2i32), host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, ops::i32_shl(l12, 2i32), host)?;
            l18 = s_i32_0;
            l13 = 0i32;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_20;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_22: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    l16 = s_i32_0;
                    'blk_23: {
                        if ops::i32_eqz(l16) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    ops::i32_store(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32, l15)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l12, l18, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l5, l14, l17, host)?;
            return Ok(l14);
        }
    }
    'blk_24: {
        if ops::i32_eq(l3, 6i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l4, s_i32_1, s_i32_2, host)?;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 23usize, l4, s_i32_1, s_i32_2, host)?;
                }
            }
            l22 = s_i32_0;
            'blk_26: {
                if ops::i32_lt_s(l22, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l23, 32u32)?;
            'blk_27: {
                if ops::i32_ne(l12, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l23, 28u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_shl(l12, 2i32), host)?;
            l17 = s_i32_0;
            l13 = 0i32;
            'blk_28: {
                'blk_29: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_28;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_30: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32)?;
                    'blk_31: {
                        if ops::i32_ne(l15, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_29;
                    break 'blk_29;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l22, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l5, l14, l17, host)?;
            return Ok(l14);
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 7i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l14 = s_i32_0;
            'blk_33: {
                if ops::i32_eq(l14, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 25usize, l14, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l14, host)?;
            l24 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            'blk_34: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_35: {
                if ops::i32_ge_u(l13, l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
            l26 = ops::i32_add(s_i32_0, ops::i32_shl(l13, 4i32));
            s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l26, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l26, 0u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 26usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_36: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l14 = s_i32_0;
            'blk_37: {
                if ops::i32_eq(l14, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 25usize, l14, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l14, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            'blk_38: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_39: {
                if ops::i32_ge_u(l13, l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
            l26 = ops::i32_add(s_i32_0, ops::i32_shl(l13, 4i32));
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l27 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l27, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_40: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
            'blk_41: {
                if ops::i32_ne(l15, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l28 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l28, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l24, 16u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l29 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l27, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 27usize, l5, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l26, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l26, 0u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            return Ok(l14);
        }
    }
    'blk_42: {
        if ops::i32_eq(l3, 9i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            vm.deduct_1(host)?;
            'blk_44: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_45: {
                if ops::i32_ne(l15, 7i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            'blk_46: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116692i32, 1116689i32, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 9i32, l14, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_47: {
        if ops::i32_eq(l3, 10i32) != 0 {
            l53 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_48: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_2, host)?;
                    l53 = ops::i32_add(1i32, s_i32_1);
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            'blk_49: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
                    l30 = s_i32_0;
                    'blk_50: {
                        if l30 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l30, 16u32)?;
                            'blk_51: {
                                if ops::i32_and(l53, ops::i32_ne(ops::i32_sub(l53, 1i32), s_i32_2)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l0, l30, host)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 31usize, l4, l53, s_i32_2, s_i32_3, s_i32_4, host)?;
            l31 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l31, 32u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 35i32, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l31, 28u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_52: {
        if ops::i32_eq(l3, 11i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            vm.deduct_1(host)?;
            'blk_53: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_54: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l32, host)?;
            l12 = s_i32_0;
            'blk_55: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    l34 = s_i32_0;
                    l13 = 0i32;
                    'blk_56: {
                        'blk_57: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l34, host)?;
                            if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                break 'blk_56;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l34, l13, host)?;
                            l30 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l30, 4u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l1, 8u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l1, 12u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 32usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                            'blk_58: {
                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
                                    'blk_59: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l15 = s_i32_0;
                                            'blk_60: {
                                                if ops::i32_eq(l15, 1i32) != 0 {
                                                    return Ok(1i32);
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_ne(l15, l14) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 33usize, l5, s_i32_1, l14, l19, host)?;
                                        }
                                    }
                                    return Ok(0i32);
                                }
                            }
                            l13 = ops::i32_add(l13, 1i32);
                            continue 'blk_57;
                            break 'blk_57;
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            l35 = -1i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            'blk_62: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_63: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_64: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
                    l35 = s_i32_0;
                }
            }
            'blk_65: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, l19)?;
                    ops::i32_store(vm, 0, l30, 16u32, l14)?;
                    ops::i32_store(vm, 0, l30, 20u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 24u32, l35)?;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, s_i32_0, l30, host)?;
                }
            }
            return Ok(0i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_66: {
        if ops::i32_eq(l3, 12i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_67: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_68: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_69: {
                if ops::i32_ne(l15, l14) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l32, host)?;
            l12 = s_i32_0;
            'blk_70: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, l19)?;
                    ops::i32_store(vm, 0, l30, 16u32, l14)?;
                    ops::i32_store(vm, 0, l30, 20u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 24u32, -1i32)?;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, s_i32_0, l30, host)?;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_71: {
        if ops::i32_eq(l3, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_72: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
            l30 = s_i32_0;
            'blk_73: {
                if ops::i32_eqz(l30) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 20u32)?;
            'blk_74: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 16u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_75: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
                    'blk_76: {
                        if ops::i32_ne(s_i32_0, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_77: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_78: {
                if ops::i32_ne(l15, l14) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            'blk_79: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 33usize, l5, s_i32_1, l14, l19, host)?;
                } else {
                    s_i32_2 = ops::i32_load(vm, 0, l30, 12u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, s_i32_2, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                    l35 = s_i32_0;
                    'blk_80: {
                        if ops::i32_ge_s(l35, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l35, host)?;
                        }
                    }
                }
            }
            return Ok(0i32);
        }
    }
    'blk_81: {
        if ops::i32_or(ops::i32_eq(l3, 14i32), ops::i32_eq(l3, 24i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_82: {
                if ops::i32_and(ops::i32_eq(l3, 14i32), s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Ok(0i32);
        }
    }
    'blk_83: {
        if ops::i32_eq(l3, 16i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l0, s_i32_1, l2, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_84: {
        if ops::i32_eq(l3, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_85: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_add(16i32, ops::i32_shl(l12, 2i32)), host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, ops::i32_add(4i32, ops::i32_shl(l12, 2i32)), host)?;
            l18 = s_i32_0;
            l13 = 0i32;
            'blk_86: {
                'blk_87: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_86;
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_2, host)?;
                    ops::i32_store(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32, s_i32_1)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_87;
                    break 'blk_87;
                }
            }
            l36 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_88: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l0, s_i32_1, s_i32_2, host)?;
                    l36 = s_i32_0;
                }
            }
            'blk_89: {
                if l36 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 16u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l37, l12, l18, host)?;
                    'blk_90: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 38usize, l4, s_i32_1, s_i32_2, s_i32_3, l12, l18, host)?;
                    l37 = s_i32_0;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l37, 32u32)?;
            l14 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l38 = ops::i32_and(l2, ops::i32_eq(s_i32_1, s_i32_2));
            l13 = 0i32;
            'blk_91: {
                'blk_92: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_91;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_93: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_92;
                    break 'blk_92;
                }
            }
            'blk_94: {
                if ops::i32_eqz(l36) != 0 {
                    'blk_95: {
                        if l38 != 0 {
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                            l13 = 0i32;
                            'blk_96: {
                                'blk_97: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_96;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_97;
                                    break 'blk_97;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l37, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 18i32, s_i32_2, host)?;
                            return Ok(1i32);
                        } else {
                            l13 = 0i32;
                            'blk_98: {
                                'blk_99: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_98;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_99;
                                    break 'blk_99;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l37, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            'blk_100: {
                                if ops::i32_eq(l14, 1i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                                }
                            }
                            return Ok(l14);
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 20u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
                    l40 = s_i32_0;
                    l13 = 0i32;
                    'blk_101: {
                        'blk_102: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l39, host)?;
                            if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                break 'blk_101;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l39, l13, host)?;
                            l41 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l41, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l41, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
                            l30 = s_i32_0;
                            'blk_103: {
                                if ops::i32_eqz(l30) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                            'blk_104: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                                    'blk_105: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l40, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l0, l30, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                                    l19 = s_i32_0;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l40, l19, host)?;
                                }
                            }
                            l13 = ops::i32_add(l13, 1i32);
                            continue 'blk_102;
                            break 'blk_102;
                        }
                    }
                    'blk_106: {
                        if l38 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            'blk_107: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_108: {
                                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                                            'blk_109: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                                }
                                            }
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                            l19 = s_i32_0;
                                            'blk_110: {
                                                if ops::i32_ge_s(l19, 0i32) != 0 {
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 36i32, s_i32_2, host)?;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                            'blk_111: {
                                                if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                                }
                                            }
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                        }
                                    }
                                }
                            }
                            l13 = 0i32;
                            'blk_112: {
                                'blk_113: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_112;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l40, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_113;
                                    break 'blk_113;
                                }
                            }
                            l13 = 0i32;
                            'blk_114: {
                                'blk_115: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_114;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_115;
                                    break 'blk_115;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l36, 8u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 18i32, s_i32_2, host)?;
                            return Ok(1i32);
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            'blk_116: {
                                if s_i32_0 != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 35i32, s_i32_2, host)?;
                                }
                            }
                            l13 = 0i32;
                            'blk_117: {
                                'blk_118: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_117;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l40, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_118;
                                    break 'blk_118;
                                }
                            }
                            l13 = 0i32;
                            'blk_119: {
                                'blk_120: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_119;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_120;
                                    break 'blk_120;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l36, 8u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            'blk_121: {
                                if ops::i32_eq(l14, 1i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                                }
                            }
                            return Ok(l14);
                        }
                    }
                }
            }
        }
    }
    'blk_122: {
        if ops::i32_eq(l3, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_123: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_124: {
                if ops::i32_ne(l15, 2i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_1, host)?;
            l42 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_1, host)?;
            l43 = s_i32_0;
            'blk_125: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    s_i32_0 = l43;
                } else {
                    'blk_126: {
                        if ops::i32_eq(l43, 1i32) != 0 {
                            s_i32_0 = l42;
                        } else {
                            'blk_127: {
                                if ops::i32_eq(l42, l43) != 0 {
                                    s_i32_0 = l42;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                }
            }
            l14 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 4i32, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_add(s_i32_1, 1i32))?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            'blk_128: {
                if ops::i32_and(ops::i32_eq(l42, 1i32), ops::i32_eq(l43, 1i32)) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                    return Ok(1i32);
                }
            }
            return Ok(l14);
        }
    }
    'blk_129: {
        if ops::i32_eq(l3, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l48 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l48)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 3i32, 0i32, host)?;
            l49 = ops::i32_add(l48, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l49)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_131: {
                if ops::i32_ne(l15, 1i32) != 0 {
                    'blk_132: {
                        if ops::i32_ne(l15, 2i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 69i32, host)?;
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 13i32, ops::i32_sub(s_i32_2, l48), host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
                    l52 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l52, l51, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l42 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                    ops::i32_store(vm, 0, l52, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
                    'blk_133: {
                        if ops::i32_ne(l42, 1i32) != 0 {
                            'blk_134: {
                                if ops::i32_ne(l42, 0i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, l49), host)?;
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            return Ok(0i32);
        }
    }
    'blk_135: {
        if ops::i32_eq(l3, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_136: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_137: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l14, host)?;
            'blk_138: {
                if ops::i32_ne(l42, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 40i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l48 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l48)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 3i32, 0i32, host)?;
            l50 = ops::i32_add(l48, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l50)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 79i32, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 13i32, ops::i32_sub(s_i32_2, l48), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 108i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 26usize, l5, l20, l21, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l49 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 16i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
            l30 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l30, 12u32, l19)?;
            ops::i32_store(vm, 0, l30, 16u32, l14)?;
            ops::i32_store(vm, 0, l30, 24u32, -1i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l34, l30, host)?;
            ops::i32_store(vm, 0, l33, 0u32, l34)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
            ops::i32_store(vm, 0, l33, 4u32, s_i32_1)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l49)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l52, l51, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_139: {
                if ops::i32_and(ops::i32_ne(l15, 1i32), ops::i32_ne(l15, 0i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
            ops::i32_store(vm, 0, l52, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            ops::i32_store(vm, 0, l32, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, l50), host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            return Ok(0i32);
        }
    }
    'blk_140: {
        if ops::i32_eq(l3, 20i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l52, host)?;
            l12 = s_i32_0;
            'blk_141: {
                if ops::i32_eqz(l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l52, ops::i32_sub(l12, 1i32), host)?;
            l51 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l51, 0u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, s_i32_3), host)?;
            return Ok(1i32);
        }
    }
    'blk_142: {
        if ops::i32_eq(l3, 21i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l52, host)?;
            l12 = s_i32_0;
            'blk_143: {
                if ops::i32_eqz(l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l52, ops::i32_sub(l12, 1i32), host)?;
            l51 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l51, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, s_i32_3), host)?;
            return Ok(1i32);
        }
    }
    'blk_144: {
        if ops::i32_eq(l3, 22i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_145: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.deduct_1(host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_146: {
                if s_i32_0 != 0 {
                    'blk_147: {
                        if ops::i32_eq(l14, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 1i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_148: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_149: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
                    l16 = s_i32_0;
                    'blk_150: {
                        if l16 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                            l19 = s_i32_0;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                        } else {
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                        }
                    }
                } else {
                    'blk_151: {
                        if ops::i32_ne(l14, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 15i32, host)?;
            return Ok(1i32);
        }
    }
    'blk_152: {
        if ops::i32_eq(l3, 23i32) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
            return Ok(1i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_153: {
        if ops::i32_eq(l3, 25i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_154: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_155: {
                if ops::i32_eq(l53, 1116655i32) != 0 {
                    'blk_156: {
                        if ops::i32_lt_u(l42, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l12 = s_i32_0;
                    'blk_157: {
                        if ops::i32_eq(l12, 8i32) != 0 {
                            s_i32_0 = 1116688i32;
                        } else {
                            'blk_158: {
                                if ops::i32_eq(l12, 9i32) != 0 {
                                    s_i32_0 = 1116689i32;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    l7 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116655i32, 2i32, l7, 1114387i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(7i32);
                }
            }
            'blk_159: {
                if ops::i32_eq(l53, 1116697i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_160: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    'blk_161: {
                        if ops::i32_lt_u(l42, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_162: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
                    'blk_163: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116697i32, 2i32, 1116689i32, 1114387i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l15, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            'blk_164: {
                if ops::i32_eq(l53, 1116644i32) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_165: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116641i32), ops::i32_le_u(l53, 1116643i32)) != 0 {
                    return Ok(5i32);
                }
            }
            return Ok(l42);
        }
    }
    'blk_166: {
        if ops::i32_eq(l3, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_167: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_168: {
                if ops::i32_or(ops::i32_eq(l53, 1116645i32), ops::i32_eq(l53, 1116646i32)) != 0 {
                    'blk_169: {
                        if ops::i32_ne(l42, 2i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 4i32, 2228432i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
                    ops::i32_store(vm, 0, l0, 36u32, ops::i32_add(s_i32_1, 1i32))?;
                    'blk_170: {
                        if ops::i32_eq(l53, 1116645i32) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l43 = s_i32_0;
                            'blk_171: {
                                if ops::i32_and(ops::i32_ne(l43, 1i32), ops::i32_ne(l43, 2i32)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l43 = s_i32_0;
                            'blk_172: {
                                if ops::i32_and(ops::i32_ne(l43, 1i32), ops::i32_ne(l43, 2i32)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
                    ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
                    return Ok(2i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l42, host)?;
            l16 = s_i32_0;
            'blk_173: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l45 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            'blk_174: {
                if ops::i32_eq(l43, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l43, host)?;
            l16 = s_i32_0;
            'blk_175: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            vm.deduct_1(host)?;
            'blk_176: {
                if ops::i32_or(ops::i32_eq(l53, 1116647i32), ops::i32_eq(l53, 1116648i32)) != 0 {
                    'blk_177: {
                        if ops::i32_ne(l42, l43) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l42, host)?;
                    'blk_178: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, l42, host)?;
                    'blk_179: {
                        if s_i32_0 != 0 {
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(2i32);
                        }
                    }
                    'blk_180: {
                        if ops::i32_eq(l42, 8i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 26i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 26i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_eq(l53, 1116647i32), host)?;
                            return Ok(2i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_181: {
                        if ops::i32_eq(s_i32_0, 8i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, l15, host)?;
                            'blk_182: {
                                if s_i32_0 != 0 {
                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l15, host)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, l53, 2i32, 1116688i32, s_i32_5, 0i32, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                                    return Ok(2i32);
                                }
                            }
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 45usize, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    'blk_183: {
                        if ops::i32_eq(l53, 1116648i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 69i32, host)?;
                        }
                    }
                    return Ok(2i32);
                }
            }
            'blk_184: {
                if ops::i32_eq(l53, 1116656i32) != 0 {
                    'blk_185: {
                        if ops::i32_or(ops::i32_lt_u(l42, 8i32), ops::i32_ne(l43, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    'blk_186: {
                        if ops::i32_eq(l12, 8i32) != 0 {
                            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116656i32, 1116688i32, l15, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(l15);
                        } else {
                            'blk_187: {
                                if ops::i32_ne(l12, 9i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116656i32, 1116689i32, l15, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(l15);
                        }
                    }
                }
            }
            'blk_188: {
                if ops::i32_eq(l53, 1116658i32) != 0 {
                    'blk_189: {
                        if ops::i32_or(ops::i32_lt_u(l42, 8i32), ops::i32_ne(l42, l43)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_190: {
                        if ops::i32_ne(s_i32_0, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_4 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116658i32, 1116688i32, s_i32_4, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                }
            }
            'blk_191: {
                if ops::i32_eq(l53, 1116693i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_192: {
                        if ops::i32_or(s_i32_0, ops::i32_ne(l43, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116693i32, 1116689i32, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 9i32, l42, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_193: {
                if ops::i32_eq(l53, 1116694i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_194: {
                        if ops::i32_or(s_i32_0, ops::i32_lt_u(l42, 8i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_195: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 9i32), ops::i32_ne(s_i32_1, l43)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116694i32, 1116689i32, l43, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
            'blk_196: {
                if ops::i32_eq(l53, 1116695i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_197: {
                        if ops::i32_or(s_i32_0, ops::i32_lt_u(l42, 8i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_198: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l15, host)?;
                    'blk_199: {
                        if ops::i32_ne(l43, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116695i32, 1116689i32, l15, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
            vm.deduct_1(host)?;
            'blk_200: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116637i32), ops::i32_le_u(l53, 1116640i32)) != 0 {
                    'blk_201: {
                        if ops::i32_ne(l43, 5i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                }
            }
            'blk_202: {
                if ops::i32_ne(l42, l43) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            'blk_203: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116649i32), ops::i32_le_u(l53, 1116652i32)) != 0 {
                    return Ok(2i32);
                }
            }
            return Ok(l42);
        }
    }
    'blk_204: {
        if ops::i32_eq(l3, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_205: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l42, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l45 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            'blk_206: {
                if ops::i32_eq(l43, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_207: {
                if ops::i32_ne(l43, 7i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228434i32, host)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l44 = s_i32_0;
            'blk_208: {
                if ops::i32_eq(l44, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l47 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            'blk_209: {
                if ops::i32_lt_u(l42, 8i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
            l24 = s_i32_0;
            'blk_210: {
                if ops::i32_eq(l53, 1116657i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_211: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 8i32), ops::i32_ne(l44, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_4 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116657i32, 1116688i32, s_i32_4, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_212: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_213: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 9i32), ops::i32_ne(s_i32_1, l44)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116696i32, 1116689i32, l44, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
        }
    }
    'blk_214: {
        if ops::i32_eq(l3, 28i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_215: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l42, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l14, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116653i32, 3i32, 1114414i32, s_i32_5, s_i32_6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            return Ok(l14);
        }
    }
    'blk_216: {
        if ops::i32_eq(l3, 29i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_6cc566848717(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_217: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l42, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l14, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116654i32, 3i32, 1114415i32, s_i32_5, s_i32_6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            return Ok(l14);
        }
    }
    vm.deduct_1(host)?;
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ef670a0e1ea9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 32u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
    l8 = s_i32_0;
    l9 = -1i32;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_and(l3, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, 4i32, 1886614111i64, 0i64, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l8, l17, 4i32, 2228432i32, host)?;
            l9 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l11 = s_i32_0;
    'blk_2: {
        if l4 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, 107i32, l14, host)?;
                    l17 = s_i32_0;
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_3 = ops::i32_load(vm, 0, l15, 12u32)?;
                    s_i32_0 = l8;
                    s_i32_1 = l17;
                    'blk_5: {
                        if s_i32_3 != 0 {
                            s_i32_3 = 2228432i32;
                        } else {
                            s_i32_3 = ops::i32_load(vm, 0, l15, 8u32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_3, host)?;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
                    l18 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                    ops::i32_store(vm, 0, l18, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    ops::i32_store(vm, 0, l18, 4u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 12u32)?;
                    ops::i32_store(vm, 0, l18, 8u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l18, 12u32, l16)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 8u32)?;
                    ops::i32_store(vm, 0, l18, 16u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 12u32)?;
                    ops::i32_store(vm, 0, l18, 20u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l18, 24u32, -1i32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l18, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 24u32)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, l14, host)?;
            l20 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l20, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, s_i32_2, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l17 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l17, 112i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l17, 95i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l20, 8u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 12usize, l17, s_i32_1, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l17, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l17, 4u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l21, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l8, s_i32_1, s_i32_2, s_i32_3, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
            l18 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
            ops::i32_store(vm, 0, l18, 0u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l20, 8u32)?;
            ops::i32_store(vm, 0, l18, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, l16)?;
            ops::i32_store(vm, 0, l18, 16u32, l21)?;
            ops::i32_store(vm, 0, l18, 20u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 24u32, -1i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l18, host)?;
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_9: {
        if ops::i32_and(ops::i32_eqz(l3), s_i32_1) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l8, 16i32, s_i32_2, host)?;
        }
    }
    l10 = -1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l8, 2228432i32, host)?;
            l10 = s_i32_0;
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l8, 35i32, s_i32_2, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l8, 33i32, l10, host)?;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l22 = s_i32_0;
    'blk_11: {
        if l5 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_12;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l22, s_i32_1, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l11)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    ops::i32_store(vm, 0, l23, 4u32, s_i32_1)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l22, l23, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 48i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l0)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 15usize, host)?;
    ops::i32_store(vm, 0, l24, 4u32, s_i32_1)?;
    ops::i32_store(vm, 0, l24, 8u32, l3)?;
    ops::i32_store(vm, 0, l24, 12u32, l6)?;
    ops::i32_store(vm, 0, l24, 16u32, l10)?;
    ops::i32_store(vm, 0, l24, 20u32, l9)?;
    ops::i32_store(vm, 0, l24, 24u32, l8)?;
    ops::i32_store(vm, 0, l24, 28u32, l22)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    ops::i32_store(vm, 0, l24, 32u32, s_i32_1)?;
    ops::i32_store(vm, 0, l24, 36u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 40u32, 0i32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 28u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l24, s_i32_1, 1i32, host)?;
    l25 = s_i32_0;
    'blk_14: {
        if ops::i32_ne(l25, 1i32) != 0 {
            'blk_15: {
                if ops::i32_ne(l25, l6) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            'blk_16: {
                if l7 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l8, l7, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l8, 33i32, l26, host)?;
                    dispatch.call_p_i32_ret_void(vm, c_map, 17usize, l24, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l8, 32i32, l26, host)?;
                } else {
                    dispatch.call_p_i32_ret_void(vm, c_map, 17usize, l24, host)?;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l8, host)?;
    l27 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 19usize, l1, l27, s_i32_2, host)?;
    return Ok(());
    }

}
