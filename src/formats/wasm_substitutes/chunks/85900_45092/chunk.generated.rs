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

//! Generated native Rust WebAssembly substitute chunk `85900_45092`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_66405653e118(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_le_s(l0, 0i32) != 0 {
            l0 = 8i32;
        }
    }
    l1 = ops::i32_and(ops::i32_add(l0, 7i32), -8i32);
    s_i32_0 = vm.heap_ptr;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_u(l2, 256i32) != 0 {
            l2 = 256i32;
        }
    }
    l2 = ops::i32_and(ops::i32_add(l2, 7i32), -8i32);
    l3 = ops::i32_add(l2, l1);
    'blk_3: {
        if ops::i32_lt_u(l3, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.memory_size(0)?;
    l4 = ops::i32_shl(s_i32_0, 16i32);
    'blk_4: {
        if ops::i32_gt_u(l3, l4) != 0 {
            l5 = ops::i32_shr_u(ops::i32_add(ops::i32_sub(l3, l4), 65535i32), 16i32);
            s_i32_0 = vm.memory_grow(0, l5, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, -1i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    vm.heap_ptr = l3;
    vm.memory_fill(0, l2, 0i32, l1, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_35b7c50ecb12(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 0u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_659255fc8c6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_ed6f69cce872(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l1, host)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_3f963d057095(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_lt_s(l0, 4i32) != 0 {
            l0 = 4i32;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_shl(l0, 4i32), host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_bd7805e04efc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    return Ok(ops::i32_shr_u(s_i32_0, 4i32));
    }

    #[inline(never)]
    pub fn f_a852e5bb1f92(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_ge_u(l1, ops::i32_shr_u(s_i32_1, 4i32)) != 0 {
            return Ok(0i64);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l1, 4i32)), 0u32)?;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_1c75fb93c425(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_ge_u(l1, ops::i32_shr_u(s_i32_1, 4i32)) != 0 {
            return Ok(0i64);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(ops::i32_add(s_i32_0, ops::i32_shl(l1, 4i32)), 8i32), 0u32)?;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_820ed94ec3e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_ge_u(l1, ops::i32_shr_u(s_i32_1, 4i32)) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l1, 4i32)), 0u32)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(ops::i32_add(s_i32_0, ops::i32_shl(l1, 4i32)), 8i32), 0u32)?;
    l3 = s_i64_0;
    'blk_2: {
        if ops::i64_ne(l3, 0i64) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_3: {
        if ops::i64_gt_u(l2, 67108863i64) != 0 {
            return Ok(-1i32);
        }
    }
    return Ok(ops::i32_wrap_i64(l2));
    }

    #[inline(never)]
    pub fn f_eec8fcd34bde(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_2: {
        if ops::i64_lt_u(l0, 1114112i64) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_3: {
        if ops::i64_gt_u(l0, 2228223i64) != 0 {
            return Ok(-1i32);
        }
    }
    return Ok(ops::i32_wrap_i64(ops::i64_sub(l0, 1114112i64)));
    }

    #[inline(never)]
    pub fn f_330cdfcd1a30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_2: {
        if ops::i64_lt_u(l0, 2228224i64) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_3: {
        if ops::i64_gt_u(l0, 3342335i64) != 0 {
            return Ok(-1i32);
        }
    }
    return Ok(ops::i32_wrap_i64(ops::i64_sub(l0, 2228224i64)));
    }

    #[inline(never)]
    pub fn f_926487e02816(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(ops::i32_and(ops::i64_ge_u(l0, 8589934592i64), ops::i64_le_u(l0, 17179869183i64)));
    }

    #[inline(never)]
    pub fn f_5c20a84a1985(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 0usize, l0, l1, host)?;
    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_0, s_i64_1, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_b5aef7854c3d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    vm.deduct_1(host)?;
    return Ok(ops::i32_and(ops::i64_eq(l0, l2), ops::i64_eq(l1, l3)));
    }

    #[inline(never)]
    pub fn f_f5cbc0bd8fa7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ne(l1, l3) != 0 {
            s_i32_0 = ops::i64_lt_u(l1, l3);
        } else {
            s_i32_0 = ops::i64_lt_u(l0, l2);
        }
    }
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_60e2acefc535(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 16i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = ops::i32_add(s_i32_0, l3);
    ops::i64_store(vm, 0, l4, 0u32, l1)?;
    ops::i64_store(vm, 0, l4, 8u32, l2)?;
    ops::i32_store(vm, 0, l0, 4u32, ops::i32_add(l3, 16i32))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_1ce7ac23a9fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 0usize, l0, ops::i64_extend_i32_u(l1), 0i64, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_a70343c562c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 0usize, l0, l1, 0i64, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_894e5329f93a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_gt_u(l3, l4) != 0 {
            l3 = l4;
        }
    }
    'blk_2: {
        if ops::i32_ge_u(l2, l3) != 0 {
            return Ok(());
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, ops::i32_add(s_i32_1, ops::i32_shl(l2, 4i32)), ops::i32_shl(ops::i32_sub(l3, l2), 4i32), host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_b220e7cd5de3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l1, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 1usize, l0, l1, 0i32, s_i32_3, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_37bb1bbe362f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_gt_u(l1, l2) != 0 {
            l1 = l2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_sub(l2, l1), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 1usize, l3, l0, l1, l2, host)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_925679f2bb59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_b74d2e13da93(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 256i32, host)?;
    l0 = s_i32_0;
    l1 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, 64i32) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            ops::i32_store(vm, 0, ops::i32_add(l0, ops::i32_shl(l1, 2i32)), 0u32, s_i32_1)?;
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_7bcff9c832c7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    vm.deduct_1(host)?;
    return Ok(ops::i32_and(ops::i32_wrap_i64(ops::i64_xor(ops::i64_xor(l0, ops::i64_shr_u(l0, 32i64)), l1)), 63i32));
    }

    #[inline(never)]
    pub fn f_1bab24149a88(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 0usize, l1, l2, host)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l0, ops::i32_shl(s_i32_1, 2i32)), 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l3, l5, host)?;
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l3, l5, host)?;
            s_i32_0 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_0, s_i64_1, l1, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_add7abca2ba9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, l0, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l0, ops::i32_shl(s_i32_1, 2i32)), 0u32)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 2usize, l3, l1, l2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_b75ad06ae99b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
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
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_0, s_i64_1, l1, l2, host)?;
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
    pub fn f_215814e90476(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, l0, l1, l2, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, l0, l1, l2, host)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6290ff0081a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            vm.set_mapped_i64(g_map, 0usize, l1)?;
            return Ok(l0);
        }
    }
    'blk_2: {
        if ops::i32_ge_u(l2, 128i32) != 0 {
            vm.set_mapped_i64(g_map, 0usize, 0i64)?;
            return Ok(0i64);
        }
    }
    'blk_3: {
        if ops::i32_ge_u(l2, 64i32) != 0 {
            vm.set_mapped_i64(g_map, 0usize, 0i64)?;
            return Ok(ops::i64_shr_u(l1, ops::i64_extend_i32_u(ops::i32_sub(l2, 64i32))));
        }
    }
    vm.set_mapped_i64(g_map, 0usize, ops::i64_shr_u(l1, ops::i64_extend_i32_u(l2)))?;
    return Ok(ops::i64_or(ops::i64_shr_u(l0, ops::i64_extend_i32_u(l2)), ops::i64_shl(l1, ops::i64_extend_i32_u(ops::i32_sub(64i32, l2)))));
    }

    #[inline(never)]
    pub fn f_2fe50d405806(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            s_i32_0 = ops::i32_wrap_i64(ops::i64_clz(l1));
        } else {
            s_i32_0 = ops::i32_add(64i32, ops::i32_wrap_i64(ops::i64_clz(l0)));
        }
    }
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_6c61a1283620(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_and(ops::i64_eqz(l2), ops::i64_le_u(l1, 127i64)) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_wrap_i64(l1), host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i32_and(ops::i64_eqz(l2), ops::i64_le_u(l1, 68719476735i64)) != 0 {
            'blk_3: {
                if ops::i64_le_u(l1, 2047i64) != 0 {
                    l3 = 1i32;
                    l4 = 192i32;
                } else {
                    'blk_4: {
                        if ops::i64_le_u(l1, 65535i64) != 0 {
                            l3 = 2i32;
                            l4 = 224i32;
                        } else {
                            'blk_5: {
                                if ops::i64_le_u(l1, 2097151i64) != 0 {
                                    l3 = 3i32;
                                    l4 = 240i32;
                                } else {
                                    'blk_6: {
                                        if ops::i64_le_u(l1, 67108863i64) != 0 {
                                            l3 = 4i32;
                                            l4 = 248i32;
                                        } else {
                                            'blk_7: {
                                                if ops::i64_le_u(l1, 2147483647i64) != 0 {
                                                    l3 = 5i32;
                                                    l4 = 252i32;
                                                } else {
                                                    l3 = 6i32;
                                                    l4 = 254i32;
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
            l5 = ops::i32_mul(l3, 6i32);
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(l4, ops::i32_wrap_i64(ops::i64_shr_u(l1, ops::i64_extend_i32_u(l5)))), host)?;
            l6 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l3) != 0 {
                        break 'blk_8;
                    }
                    l7 = ops::i32_mul(ops::i32_sub(ops::i32_sub(l3, 1i32), l6), 6i32);
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_wrap_i64(ops::i64_shr_u(l1, ops::i64_extend_i32_u(l7))), 63i32)), host)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            return Ok(());
        }
    }
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l8 = ops::i32_sub(128i32, s_i32_1);
    'blk_10: {
        if ops::i32_le_u(l8, 38i32) != 0 {
            l9 = 0i32;
        } else {
            s_i32_0 = ops::i32_div_u(ops::i32_add(ops::i32_sub(l8, 38i32), 5i32), 6i32)?;
            l9 = s_i32_0;
        }
    }
    l3 = ops::i32_add(l9, 6i32);
    l5 = ops::i32_mul(l3, 6i32);
    'blk_11: {
        if ops::i32_lt_u(l5, 128i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_i32_ret_i64(vm, c_map, 2usize, l1, l2, l5, host)?;
            l11 = s_i64_0;
            l10 = ops::i32_and(ops::i32_wrap_i64(l11), 3i32);
        } else {
            l10 = 0i32;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 255i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_or(ops::i32_shl(l9, 2i32), l10)), host)?;
    l6 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l3) != 0 {
                break 'blk_12;
            }
            l7 = ops::i32_mul(ops::i32_sub(ops::i32_sub(l3, 1i32), l6), 6i32);
            s_i64_0 = dispatch.call_p_i64_i64_i32_ret_i64(vm, c_map, 2usize, l1, l2, l7, host)?;
            l11 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, ops::i32_or(128i32, ops::i32_and(ops::i32_wrap_i64(l11), 63i32)), host)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f59c6d74029b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(ops::i32_shl(l1, 2i32), 64i32), host)?;
    l3 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 4usize, l3, s_i64_1, s_i64_2, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_a002c72757cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_u(l2, 128i32) != 0 {
            vm.set_mapped_i64(g_map, 0usize, ops::i64_extend_i32_u(l2))?;
            vm.set_mapped_i64(g_map, 1usize, 0i64)?;
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_lt_u(l2, 194i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 255i32) != 0 {
            'blk_5: {
                if ops::i32_gt_u(ops::i32_add(l0, 2i32), l1) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
            l3 = s_i32_0;
            'blk_6: {
                if ops::i32_ne(ops::i32_and(l3, 192i32), 128i32) != 0 {
                    return Ok(0i32);
                }
            }
            l5 = ops::i32_and(ops::i32_shr_u(l3, 2i32), 15i32);
            l6 = ops::i32_add(8i32, l5);
            'blk_7: {
                if ops::i32_gt_u(ops::i32_add(l0, l6), l1) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
            l4 = s_i32_0;
            'blk_8: {
                if ops::i32_eqz(l5) != 0 {
                    'blk_9: {
                        if ops::i32_eqz(ops::i32_and(l3, 3i32)) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_10: {
                        if ops::i32_and(ops::i32_eqz(ops::i32_and(l3, 3i32)), ops::i32_eqz(ops::i32_and(l4, 60i32))) != 0 {
                            return Ok(0i32);
                        }
                    }
                }
            }
            l9 = ops::i64_extend_i32_u(ops::i32_and(l3, 3i32));
            l10 = 0i64;
            l7 = 2i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l7), 0u32)?;
                    l8 = s_i32_0;
                    'blk_13: {
                        if ops::i32_ne(ops::i32_and(l8, 192i32), 128i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    l10 = ops::i64_or(ops::i64_shl(l10, 6i64), ops::i64_shr_u(l9, 58i64));
                    l9 = ops::i64_or(ops::i64_shl(l9, 6i64), ops::i64_extend_i32_u(ops::i32_and(l8, 63i32)));
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            vm.set_mapped_i64(g_map, 0usize, l9)?;
            vm.set_mapped_i64(g_map, 1usize, l10)?;
            return Ok(l6);
        }
    }
    'blk_14: {
        if ops::i32_eq(ops::i32_and(l2, 224i32), 192i32) != 0 {
            l6 = 2i32;
            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 31i32));
            l11 = 128i64;
        } else {
            'blk_15: {
                if ops::i32_eq(ops::i32_and(l2, 240i32), 224i32) != 0 {
                    l6 = 3i32;
                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 15i32));
                    l11 = 2048i64;
                } else {
                    'blk_16: {
                        if ops::i32_eq(ops::i32_and(l2, 248i32), 240i32) != 0 {
                            l6 = 4i32;
                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 7i32));
                            l11 = 65536i64;
                        } else {
                            'blk_17: {
                                if ops::i32_eq(ops::i32_and(l2, 252i32), 248i32) != 0 {
                                    l6 = 5i32;
                                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 3i32));
                                    l11 = 2097152i64;
                                } else {
                                    'blk_18: {
                                        if ops::i32_eq(ops::i32_and(l2, 254i32), 252i32) != 0 {
                                            l6 = 6i32;
                                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 1i32));
                                            l11 = 67108864i64;
                                        } else {
                                            l6 = 7i32;
                                            l9 = 0i64;
                                            l11 = 2147483648i64;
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
            return Ok(0i32);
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
                    return Ok(0i32);
                }
            }
            l9 = ops::i64_or(ops::i64_shl(l9, 6i64), ops::i64_extend_i32_u(ops::i32_and(l8, 63i32)));
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    'blk_23: {
        if ops::i64_lt_u(l9, l11) != 0 {
            return Ok(0i32);
        }
    }
    vm.set_mapped_i64(g_map, 0usize, l9)?;
    vm.set_mapped_i64(g_map, 1usize, 0i64)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_8956c07c7369(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    l2 = ops::i32_add(l0, l1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(ops::i32_shr_u(l1, 2i32), 4i32), host)?;
    l3 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l0, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_eqz(l4) != 0 {
                    return Ok(0i32);
                }
            }
            s_i64_1 = vm.get_mapped_i64(g_map, 0usize)?;
            s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 2usize, l3, s_i64_1, s_i64_2, host)?;
            l0 = ops::i32_add(l0, l4);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_39cc366f3d86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(l0, 2i32), host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1114664i32, host)?;
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l0) != 0 {
                break 'blk_2;
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, l5), 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1114665i32, host)?;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_34024b523062(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_lt_u(s_i32_0, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    return Ok(ops::i32_eq(s_i32_0, 1114664i32));
    }

    #[inline(never)]
    pub fn f_e77bc9ee5bb2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_eqz(l1) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 48i32, host)?;
            return Ok(());
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i64_eqz(l1) != 0 {
                break 'blk_2;
            }
            s_i64_2 = ops::i64_rem_u(l1, 10i64)?;
            ops::i32_store8(vm, 0, ops::i32_add(l2, l3), 0u32, ops::i32_add(48i32, ops::i32_wrap_i64(s_i64_2)))?;
            s_i64_0 = ops::i64_div_u(l1, 10i64)?;
            l1 = s_i64_0;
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
    pub fn f_ff205126c5b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_or(ops::i64_ne(l2, 0i64), ops::i64_ge_u(l1, 3342336i64)) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 108i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l0, l1, host)?;
            return Ok(());
        }
    }
    'blk_2: {
        if ops::i64_ge_u(l1, 2228224i64) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 102i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l0, ops::i64_sub(l1, 2228224i64), host)?;
            return Ok(());
        }
    }
    'blk_3: {
        if ops::i64_ge_u(l1, 1114112i64) != 0 {
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l0, ops::i64_sub(l1, 1114112i64), host)?;
            return Ok(());
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 117i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 1usize, l0, l1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_55623d4771fd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l1, l3), 0u32)?;
            l4 = s_i32_0;
            l5 = ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 65i32), ops::i32_le_u(l4, 90i32)), ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 97i32), ops::i32_le_u(l4, 122i32)), ops::i32_eq(l4, 95i32)));
            l6 = ops::i32_and(ops::i32_ge_u(l4, 48i32), ops::i32_le_u(l4, 57i32));
            'blk_4: {
                if ops::i32_eqz(l3) != 0 {
                    'blk_5: {
                        if ops::i32_eqz(l5) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_6: {
                        if ops::i32_eqz(ops::i32_or(l5, l6)) != 0 {
                            return Ok(0i32);
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_78cb8a7383e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_and(ops::i64_eqz(l2), ops::i64_le_u(l1, 67108863i64)) != 0 {
            l3 = ops::i32_wrap_i64(l1);
            'blk_2: {
                if ops::i32_or(ops::i32_eq(l3, 1114315i32), ops::i32_or(ops::i32_eq(l3, 1114367i32), ops::i32_or(ops::i32_eq(l3, 1114728i32), ops::i32_eq(l3, 1116351i32)))) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114367i32, host)?;
                }
            }
        }
    }
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, l0, l1, l2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e7c7ee7f0784(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_and(ops::i64_eqz(l2), ops::i64_le_u(l1, 67108863i64)) != 0 {
            l4 = ops::i32_wrap_i64(l1);
            'blk_2: {
                if ops::i32_or(ops::i32_eq(l4, 1114367i32), ops::i32_or(ops::i32_eq(l4, 1114315i32), ops::i32_or(ops::i32_eq(l4, 1114728i32), ops::i32_and(l3, ops::i32_or(ops::i32_eq(l4, 1114423i32), ops::i32_eq(l4, 1114424i32)))))) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114367i32, host)?;
                }
            }
        }
    }
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 1usize, l0, l1, l2, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_bd04fb6a1178(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114382i32, host)?;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l4), 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, s_i32_1, host)?;
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114383i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_2a44d2dc8742(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114372i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114374i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114376i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114375i32, host)?;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l2, l4), 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, s_i32_1, host)?;
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l0, 1114373i32, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d8e831336501(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    return Ok(ops::i32_or(ops::i32_or(ops::i32_eq(l0, 1114358i32), ops::i32_eq(l0, 1114359i32)), ops::i32_or(ops::i32_eq(l0, 1114361i32), ops::i32_eq(l0, 1114362i32))));
    }

    #[inline(never)]
    pub fn f_f7a9ff8bb777(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l3 = s_i32_0;
    l4 = ops::i32_add(l1, 1i32);
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l4, host)?;
    'blk_1: {
        if ops::i32_and(ops::i32_eq(l3, 1116351i32), ops::i32_and(ops::i32_lt_u(l4, l2), ops::i32_eq(s_i32_2, 1114367i32))) != 0 {
            l5 = 3i32;
        } else {
            l5 = 2i32;
        }
    }
    l6 = ops::i32_add(l1, l5);
    'blk_2: {
        if ops::i32_gt_u(l6, l2) != 0 {
            s_i32_0 = l2;
        } else {
            s_i32_0 = l6;
        }
    }
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_a442e902e3ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l4, 1114358i32), ops::i32_eq(l4, 1114359i32)) != 0 {
                    l5 = 1114360i32;
                } else {
                    'blk_4: {
                        if ops::i32_or(ops::i32_eq(l4, 1114361i32), ops::i32_eq(l4, 1114362i32)) != 0 {
                            l5 = 1114363i32;
                        } else {
                            return Ok(l3);
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            l6 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l3, l2) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    l4 = s_i32_0;
                    'blk_7: {
                        if ops::i32_or(ops::i32_eq(l4, 1114367i32), ops::i32_eq(l4, 1116351i32)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, l2, host)?;
                            l3 = s_i32_0;
                        } else {
                            l3 = ops::i32_add(l3, 1i32);
                            'blk_8: {
                                if ops::i32_eq(l4, l5) != 0 {
                                    l6 = 1i32;
                                    break 'blk_5;
                                }
                            }
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_9: {
                if ops::i32_eqz(l6) != 0 {
                    return Ok(l3);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_c85c77e6ded8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
        }
    }
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_17318b90676d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l3 = s_i32_0;
    l4 = ops::i32_add(l1, 1i32);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l5, 1114367i32), ops::i32_eq(l5, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, l3, host)?;
                    l4 = s_i32_0;
                } else {
                    l4 = ops::i32_add(l4, 1i32);
                    'blk_4: {
                        if ops::i32_eq(l5, l2) != 0 {
                            return Ok(l4);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_d1d58eb8461d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_eq(l2, 1114372i32), ops::i32_eq(l2, 1114382i32)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, l3, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    l5 = ops::i32_add(l1, 1i32);
    l6 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_or(ops::i32_ge_u(l5, l4), ops::i32_eqz(l6)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l7 = s_i32_0;
            'blk_4: {
                if ops::i32_or(ops::i32_eq(l7, 1114367i32), ops::i32_eq(l7, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l5, l4, host)?;
                    l5 = s_i32_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l7, l2) != 0 {
                            l6 = ops::i32_add(l6, 1i32);
                            l5 = ops::i32_add(l5, 1i32);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l7, l3) != 0 {
                                    l6 = ops::i32_sub(l6, 1i32);
                                    l5 = ops::i32_add(l5, 1i32);
                                } else {
                                    'blk_7: {
                                        if ops::i32_eq(l7, 1114315i32) != 0 {
                                            l5 = ops::i32_add(l5, 1i32);
                                            'blk_8: {
                                                'blk_9: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l5, l4) != 0 {
                                                        break 'blk_8;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
                                                    l7 = s_i32_0;
                                                    l5 = ops::i32_add(l5, 1i32);
                                                    if ops::i32_eq(l7, 1114316i32) != 0 {
                                                        break 'blk_8;
                                                    }
                                                    continue 'blk_9;
                                                    break 'blk_9;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
                                                    l5 = s_i32_0;
                                                } else {
                                                    'blk_11: {
                                                        if ops::i32_eq(l7, 1114372i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, l5, 1114373i32, host)?;
                                                            l5 = s_i32_0;
                                                        } else {
                                                            'blk_12: {
                                                                if ops::i32_eq(l7, 1114382i32) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l0, l5, 1114383i32, host)?;
                                                                    l5 = s_i32_0;
                                                                } else {
                                                                    l5 = ops::i32_add(l5, 1i32);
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
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_60696d2fceea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l1, l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 1114367i32) != 0 {
            l4 = ops::i32_add(l1, 1i32);
            'blk_3: {
                if ops::i32_ge_u(l4, l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l4, host)?;
            vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
            vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l4, 1i32))?;
            return Ok(1i32);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 1116351i32) != 0 {
            l4 = ops::i32_add(l1, 1i32);
            'blk_5: {
                if ops::i32_ge_u(l4, l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                    l5 = ops::i32_add(l1, 2i32);
                    'blk_7: {
                        if ops::i32_ge_u(l5, l2) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l5, host)?;
                    vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l5, host)?;
                    vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
                    vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l5, 1i32))?;
                    return Ok(1i32);
                } else {
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
                    vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l4, host)?;
                    vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
                    vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l4, 1i32))?;
                    return Ok(1i32);
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l1, host)?;
    vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l1, host)?;
    vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
    vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l1, 1i32))?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_fe0754cec4f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_ge_u(l1, s_i32_1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
            vm.set_mapped_i64(g_map, 0usize, 0i64)?;
            vm.set_mapped_i64(g_map, 1usize, 0i64)?;
            vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l1, 1i32))?;
            vm.set_mapped_i32(g_map, 3usize, 0i32)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    vm.set_mapped_i32(g_map, 3usize, 1i32)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_d4072717090d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l1, l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 1114367i32) != 0 {
            l4 = ops::i32_add(l1, 1i32);
            'blk_3: {
                if ops::i32_ge_u(l4, l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l4, host)?;
            vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
            vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l4, 1i32))?;
            vm.set_mapped_i32(g_map, 3usize, 1i32)?;
            return Ok(1i32);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 1114728i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l1, host)?;
    vm.set_mapped_i64(g_map, 0usize, s_i64_0)?;
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l1, host)?;
    vm.set_mapped_i64(g_map, 1usize, s_i64_0)?;
    vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l1, 1i32))?;
    vm.set_mapped_i32(g_map, 3usize, 0i32)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_7fa0d3cf52e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_ge_u(l1, l2), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    l3 = ops::i32_add(l1, 1i32);
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l4, 1114383i32) != 0 {
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    vm.set_mapped_i32(g_map, 1usize, ops::i32_add(l3, 1i32))?;
                    return Ok(1i32);
                }
            }
            'blk_5: {
                if ops::i32_eq(l4, 1116351i32) != 0 {
                    'blk_6: {
                        if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                            'blk_8: {
                                if ops::i32_ge_u(ops::i32_add(l3, 2i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l3, 2i32), host)?;
                            l5 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 2i32), host)?;
                            l6 = s_i64_0;
                            l3 = ops::i32_add(l3, 3i32);
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l3, 1i32), host)?;
                            l5 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 1i32), host)?;
                            l6 = s_i64_0;
                            l3 = ops::i32_add(l3, 2i32);
                        }
                    }
                } else {
                    'blk_9: {
                        if ops::i32_eq(l4, 1114367i32) != 0 {
                            'blk_10: {
                                if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l3, 1i32), host)?;
                            l5 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 1i32), host)?;
                            l6 = s_i64_0;
                            l3 = ops::i32_add(l3, 2i32);
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
                            l5 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                            l6 = s_i64_0;
                            l3 = ops::i32_add(l3, 1i32);
                        }
                    }
                }
            }
            'blk_11: {
                if ops::i32_or(ops::i64_ne(l6, 0i64), ops::i64_gt_u(l5, 127i64)) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, ops::i32_wrap_i64(l5), host)?;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_f1e8b75cd721(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_gt_u(ops::i32_add(l1, 5i32), l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l1, 1i32), host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1114374i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l1, 2i32), host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l1, 3i32), host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 1114375i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    l4 = ops::i32_add(l1, 4i32);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l2) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l5, 1114373i32) != 0 {
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    vm.set_mapped_i32(g_map, 1usize, l6)?;
                    vm.set_mapped_i32(g_map, 2usize, ops::i32_add(l4, 1i32))?;
                    return Ok(1i32);
                }
            }
            'blk_8: {
                if ops::i32_eq(l5, 1116351i32) != 0 {
                    'blk_9: {
                        if ops::i32_ge_u(ops::i32_add(l4, 1i32), l2) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l4, 1i32), host)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                            'blk_11: {
                                if ops::i32_ge_u(ops::i32_add(l4, 2i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l4, 2i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l4, 2i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l6, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 3i32);
                        } else {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l4, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l4, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l6, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 2i32);
                        }
                    }
                } else {
                    'blk_12: {
                        if ops::i32_eq(l5, 1114367i32) != 0 {
                            'blk_13: {
                                if ops::i32_ge_u(ops::i32_add(l4, 1i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l4, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l4, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l6, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 2i32);
                        } else {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l4, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l6, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 1i32);
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_257f99a3c41a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_ge_u(l1, l2), ops::i32_ne(s_i32_1, 1114372i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l1, 1i32), host)?;
    'blk_2: {
        if ops::i32_and(ops::i32_lt_u(ops::i32_add(l1, 4i32), l2), ops::i32_eq(s_i32_1, 1114374i32)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_0;
    l3 = ops::i32_add(l1, 1i32);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l4, 1114373i32) != 0 {
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    vm.set_mapped_i32(g_map, 1usize, ops::i32_add(l3, 1i32))?;
                    return Ok(1i32);
                }
            }
            'blk_8: {
                if ops::i32_eq(l4, 1116351i32) != 0 {
                    'blk_9: {
                        if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                            'blk_11: {
                                if ops::i32_ge_u(ops::i32_add(l3, 2i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 2i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i32_add(l3, 2i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l5, s_i64_1, s_i64_2, host)?;
                            l3 = ops::i32_add(l3, 3i32);
                        } else {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i32_add(l3, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l5, s_i64_1, s_i64_2, host)?;
                            l3 = ops::i32_add(l3, 2i32);
                        }
                    }
                } else {
                    'blk_12: {
                        if ops::i32_eq(l4, 1114367i32) != 0 {
                            'blk_13: {
                                if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l3, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i32_add(l3, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l5, s_i64_1, s_i64_2, host)?;
                            l3 = ops::i32_add(l3, 2i32);
                        } else {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l5, s_i64_1, s_i64_2, host)?;
                            l3 = ops::i32_add(l3, 1i32);
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_65df52fbc857(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l4 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i32_gt_u(l2, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 47i32, host)?;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
            l3 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l3, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, s_i32_2, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_6ad6e7f6f67b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l6 = s_i32_0;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            l4 = l3;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l4, l2) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l1, l4), 0u32)?;
                    if ops::i32_eq(s_i32_0, 47i32) != 0 {
                        break 'blk_3;
                    }
                    l4 = ops::i32_add(l4, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            'blk_5: {
                if ops::i32_gt_u(l4, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_sub(l4, l3), host)?;
                    l5 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 1usize, l5, ops::i32_add(l1, l3), ops::i32_sub(l4, l3), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, l5, host)?;
                }
            }
            l3 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_12bafe36559b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
    'blk_2: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 1114623i32), ops::i32_ne(s_i32_1, 2228453i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 2i32), host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_3: {
        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1114422i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
    'blk_4: {
        if ops::i32_and(ops::i32_lt_u(ops::i32_add(l3, 1i32), l2), ops::i32_and(ops::i32_eq(s_i32_1, 1114628i32), ops::i32_eq(s_i32_2, 2228452i32))) != 0 {
            l3 = ops::i32_add(l3, 2i32);
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            'blk_5: {
                if ops::i32_and(ops::i32_lt_u(l3, l2), ops::i32_eq(s_i32_1, 1114625i32)) != 0 {
                    l3 = ops::i32_add(l3, 1i32);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l4 = s_i32_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i32_0;
            'blk_8: {
                if ops::i32_ge_u(l3, l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l5 = s_i32_0;
            'blk_9: {
                if ops::i32_eq(l5, 1114423i32) != 0 {
                    l3 = ops::i32_add(l3, 1i32);
                    break 'blk_6;
                }
            }
            'blk_10: {
                if ops::i32_eq(l5, 1114625i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
                    l3 = s_i32_0;
                }
            }
            'blk_11: {
                if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
            'blk_12: {
                if ops::i32_or(ops::i32_ne(s_i32_0, 1114623i32), ops::i32_ne(s_i32_1, 2228452i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, ops::i32_add(l3, 2i32), host)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_14: {
                if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
            l7 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            'blk_15: {
                if ops::i32_or(ops::i32_ge_u(l7, l2), ops::i32_ne(s_i32_1, 1114624i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l10, 4i32), host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l10) != 0 {
                        break 'blk_16;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l6, l9, host)?;
                    l11 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l6, l9, host)?;
                    'blk_18: {
                        if ops::i32_and(ops::i64_eqz(s_i64_0), ops::i64_le_u(l11, 255i64)) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, ops::i32_wrap_i64(l11), host)?;
                        }
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l8, host)?;
            l3 = ops::i32_add(l7, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_20: {
        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1114624i32)) != 0 {
            return Ok(0i32);
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    vm.set_mapped_i32(g_map, 1usize, ops::i32_add(l3, 1i32))?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_c73b4d9b0e8e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114623i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228453i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114422i32, host)?;
    'blk_1: {
        if ops::i32_lt_u(l3, 2i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114628i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228452i32, host)?;
        }
    }
    'blk_2: {
        if ops::i32_eqz(l3) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114625i32, host)?;
        }
    }
    l5 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i32_gt_u(l5, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114625i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114623i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228452i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l5, host)?;
            l7 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            'blk_6: {
                if ops::i32_and(l1, ops::i32_lt_u(l5, s_i32_2)) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l1, l5, host)?;
                    l8 = s_i64_0;
                } else {
                    l8 = 0i64;
                }
            }
            'blk_7: {
                if ops::i32_and(ops::i32_eq(l2, 1i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                } else {
                    'blk_8: {
                        if ops::i32_and(ops::i32_eq(l2, 2i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114372i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114374i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114376i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114375i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114373i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l7, host)?;
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114624i32, host)?;
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114423i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114624i32, host)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_e9d2d8666edf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    l3 = l1;
    l4 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_eqz(l4)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i32_0;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_or(ops::i32_eq(l5, 1116688i32), ops::i32_eq(l5, 1116689i32)), ops::i32_or(ops::i32_eq(l5, 1116786i32), ops::i32_eq(l5, 1116787i32))) != 0 {
                    l3 = ops::i32_add(l3, 1i32);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l5, 1114374i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, 1114374i32, 1114375i32, host)?;
                            l3 = s_i32_0;
                            l4 = ops::i32_sub(l4, 1i32);
                        } else {
                            'blk_5: {
                                if ops::i32_eq(l5, 1116784i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l3, 1i32), 1114422i32, 1114423i32, host)?;
                                    l3 = s_i32_0;
                                    l4 = ops::i32_sub(l4, 1i32);
                                } else {
                                    'blk_6: {
                                        if ops::i32_or(ops::i32_eq(l5, 1116785i32), ops::i32_eq(l5, 1116791i32)) != 0 {
                                            l3 = ops::i32_add(l3, 1i32);
                                            'blk_7: {
                                                if ops::i32_lt_u(l3, l2) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                                                    'blk_8: {
                                                        if ops::i32_eq(s_i32_0, 1114382i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
                                                            'blk_9: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                    l3 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                                                            'blk_10: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                    l3 = s_i32_0;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            l4 = ops::i32_sub(l4, 1i32);
                                        } else {
                                            l3 = ops::i32_add(l3, 1i32);
                                            l4 = ops::i32_sub(l4, 1i32);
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
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_449247900311(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_lt_s(l0, 0i32) != 0 {
            return Ok(0i32);
        }
    }
    'blk_2: {
        if ops::i32_and(ops::i32_ge_u(l0, 1116333i32), ops::i32_le_u(l0, 1116350i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_and(ops::i32_ge_u(l0, 1116568i32), ops::i32_le_u(l0, 1116571i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_4: {
        if ops::i32_and(ops::i32_ge_u(l0, 1116661i32), ops::i32_le_u(l0, 1116684i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_5: {
        if ops::i32_and(ops::i32_ge_u(l0, 1116721i32), ops::i32_le_u(l0, 1116727i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_6: {
        if ops::i32_and(ops::i32_ge_u(l0, 1116786i32), ops::i32_le_u(l0, 1116791i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_7: {
        if ops::i32_or(ops::i32_eq(l0, 1114376i32), ops::i32_or(ops::i32_eq(l0, 1114386i32), ops::i32_eq(l0, 1114752i32))) != 0 {
            return Ok(1i32);
        }
    }
    'blk_8: {
        if ops::i32_and(l1, ops::i32_eq(l0, 1114372i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_9: {
        if ops::i32_or(ops::i32_or(ops::i32_eq(l0, 2228435i32), ops::i32_eq(l0, 2228436i32)), ops::i32_or(ops::i32_eq(l0, 2228569i32), ops::i32_eq(l0, 2228708i32))) != 0 {
            return Ok(1i32);
        }
    }
    return Ok(ops::i32_and(ops::i32_eqz(l2), ops::i32_eq(l0, 2228423i32)));
    }

    #[inline(never)]
    pub fn f_e646c27acfd7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l4, 1114367i32) != 0 {
                    l2 = ops::i32_add(l2, 2i32);
                    l3 = 0i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l4, 1116351i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
                            l2 = s_i32_0;
                            l3 = 0i32;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l4, 1114315i32) != 0 {
                                    l2 = ops::i32_add(l2, 1i32);
                                    'blk_7: {
                                        'blk_8: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l2, l1) != 0 {
                                                break 'blk_7;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
                                            l4 = s_i32_0;
                                            l2 = ops::i32_add(l2, 1i32);
                                            if ops::i32_eq(l4, 1114316i32) != 0 {
                                                break 'blk_7;
                                            }
                                            continue 'blk_8;
                                            break 'blk_8;
                                        }
                                    }
                                    l3 = 0i32;
                                } else {
                                    'blk_9: {
                                        if ops::i32_eq(l4, 1114382i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, 1114382i32, 1114383i32, host)?;
                                            l2 = s_i32_0;
                                            l3 = 0i32;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l4, 1114372i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, 1114372i32, 1114373i32, host)?;
                                                    l2 = s_i32_0;
                                                    l3 = 0i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, 0i32, l3, host)?;
                                                    'blk_11: {
                                                        if s_i32_0 != 0 {
                                                            return Ok(1i32);
                                                        }
                                                    }
                                                    l3 = ops::i32_eq(l4, 1114118i32);
                                                    l2 = ops::i32_add(l2, 1i32);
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
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_9696099b7457(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l5, 1114367i32), ops::i32_eq(l5, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, l2, host)?;
                    l4 = s_i32_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l4, host)?;
                            l4 = s_i32_0;
                            'blk_5: {
                                if ops::i32_gt_u(l4, l2) != 0 {
                                    l4 = l2;
                                }
                            }
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l5, 1114315i32) != 0 {
                                    l4 = ops::i32_add(l4, 1i32);
                                    'blk_7: {
                                        'blk_8: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l4, l2) != 0 {
                                                break 'blk_7;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                                            l5 = s_i32_0;
                                            l4 = ops::i32_add(l4, 1i32);
                                            if ops::i32_eq(l5, 1114316i32) != 0 {
                                                break 'blk_7;
                                            }
                                            continue 'blk_8;
                                            break 'blk_8;
                                        }
                                    }
                                } else {
                                    'blk_9: {
                                        if ops::i32_eq(l5, 1114382i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l4, 1114382i32, 1114383i32, host)?;
                                            l4 = s_i32_0;
                                            'blk_10: {
                                                if ops::i32_gt_u(l4, l2) != 0 {
                                                    l4 = l2;
                                                }
                                            }
                                        } else {
                                            'blk_11: {
                                                if ops::i32_eq(l5, 1114372i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l4, 1114372i32, 1114373i32, host)?;
                                                    l4 = s_i32_0;
                                                    'blk_12: {
                                                        if ops::i32_gt_u(l4, l2) != 0 {
                                                            l4 = l2;
                                                        }
                                                    }
                                                } else {
                                                    'blk_13: {
                                                        if ops::i32_eq(l5, 1116323i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, ops::i32_add(l4, 1i32), host)?;
                                                            l4 = s_i32_0;
                                                            'blk_14: {
                                                                if ops::i32_lt_u(l4, l2) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                                                                    l6 = s_i32_0;
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l6, 1116352i32) != 0 {
                                                                            l4 = ops::i32_add(l4, 1i32);
                                                                        } else {
                                                                            'blk_16: {
                                                                                if ops::i32_ne(l6, 1114382i32) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
                                                                                    'blk_17: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i64_0 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                            s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                            'blk_18: {
                                                                                                if ops::i32_eqz(ops::i32_and(ops::i64_eqz(s_i64_0), ops::i32_or(ops::i64_eq(s_i64_1, 1116354i64), ops::i64_eq(s_i64_2, 1114711i64)))) != 0 {
                                                                                                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                                    s_i64_2 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, l3, s_i64_1, s_i64_2, host)?;
                                                                                                }
                                                                                            }
                                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                                                                                            l4 = s_i32_0;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'blk_19: {
                                                                if ops::i32_or(ops::i32_or(ops::i32_eq(l5, 1116785i32), ops::i32_eq(l5, 1116791i32)), ops::i32_or(ops::i32_or(ops::i32_eq(l5, 1116331i32), ops::i32_eq(l5, 1116339i32)), ops::i32_or(ops::i32_eq(l5, 1116345i32), ops::i32_eq(l5, 1116309i32)))) != 0 {
                                                                    l4 = ops::i32_add(l4, 1i32);
                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                                                                    'blk_20: {
                                                                        if ops::i32_and(ops::i32_lt_u(l4, l2), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
                                                                            'blk_21: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                    s_i64_2 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, l3, s_i64_1, s_i64_2, host)?;
                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                                                                                    l4 = s_i32_0;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'blk_22: {
                                                                        if ops::i32_eq(l5, 1116314i32) != 0 {
                                                                            l4 = ops::i32_add(l4, 1i32);
                                                                            'blk_23: {
                                                                                if ops::i32_lt_u(l4, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                                                                                    'blk_24: {
                                                                                        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                                                                                            l4 = ops::i32_add(l4, 1i32);
                                                                                        } else {
                                                                                            l7 = l4;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, l7, host)?;
                                                                                            l8 = s_i32_0;
                                                                                            vm.enter_call()?;
                                                                                            let __call_res = Self::f_9696099b7457(vm, dispatch, g_map, c_map, l0, l7, l8, host);
                                                                                            vm.exit_call();
                                                                                            s_i32_0 = __call_res?;
                                                                                            l9 = s_i32_0;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l9, host)?;
                                                                                            l4 = l8;
                                                                                        }
                                                                                    }
                                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                                                                                    'blk_25: {
                                                                                        if ops::i32_and(ops::i32_lt_u(l4, l2), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
                                                                                            'blk_26: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                                    s_i64_2 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, l3, s_i64_1, s_i64_2, host)?;
                                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                                                                                                    l4 = s_i32_0;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        } else {
                                                                            l4 = ops::i32_add(l4, 1i32);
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
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_186b5ee8319b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = 0i32;
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l7, 1114367i32), ops::i32_eq(l7, 1116351i32)) != 0 {
                    'blk_4: {
                        if ops::i32_eq(l7, 1116351i32) != 0 {
                            l4 = 1i32;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, l2, host)?;
                    l6 = s_i32_0;
                    l5 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l6, host)?;
                            l6 = s_i32_0;
                            l5 = 0i32;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l7, 1114315i32) != 0 {
                                    l6 = ops::i32_add(l6, 1i32);
                                    'blk_7: {
                                        'blk_8: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l6, l2) != 0 {
                                                break 'blk_7;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
                                            l7 = s_i32_0;
                                            l6 = ops::i32_add(l6, 1i32);
                                            if ops::i32_eq(l7, 1114316i32) != 0 {
                                                break 'blk_7;
                                            }
                                            continue 'blk_8;
                                            break 'blk_8;
                                        }
                                    }
                                    l5 = 0i32;
                                } else {
                                    'blk_9: {
                                        if ops::i32_eq(l7, 1114382i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l6, 1114382i32, 1114383i32, host)?;
                                            l6 = s_i32_0;
                                            l5 = 0i32;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l7, 1114372i32) != 0 {
                                                    l4 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l6, 1114372i32, 1114373i32, host)?;
                                                    l6 = s_i32_0;
                                                    l5 = 0i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l7, 0i32, l5, host)?;
                                                    'blk_11: {
                                                        if s_i32_0 != 0 {
                                                            l4 = 1i32;
                                                        }
                                                    }
                                                    'blk_12: {
                                                        if ops::i32_or(ops::i32_eq(l7, 1116311i32), ops::i32_eq(l7, 1116312i32)) != 0 {
                                                            l8 = ops::i32_add(l6, 1i32);
                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                                                            'blk_13: {
                                                                if ops::i32_and(ops::i32_lt_u(l8, l2), ops::i32_ne(s_i32_1, 1114428i32)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l8, host)?;
                                                                    'blk_14: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_1 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                            s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l3, s_i64_1, s_i64_2, host)?;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'blk_15: {
                                                                if ops::i32_or(ops::i32_or(ops::i32_eq(l7, 1116315i32), ops::i32_eq(l7, 1116329i32)), ops::i32_or(ops::i32_eq(l7, 1116336i32), ops::i32_eq(l7, 1116342i32))) != 0 {
                                                                    l8 = ops::i32_add(l6, 2i32);
                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                                                                    'blk_16: {
                                                                        if ops::i32_and(ops::i32_lt_u(l8, l2), ops::i32_ne(s_i32_1, 1114428i32)) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l8, host)?;
                                                                            'blk_17: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_1 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                    s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l3, s_i64_1, s_i64_2, host)?;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'blk_18: {
                                                                        if ops::i32_eq(l7, 1116335i32) != 0 {
                                                                            l8 = ops::i32_add(l6, 3i32);
                                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                                                                            'blk_19: {
                                                                                if ops::i32_and(ops::i32_lt_u(l8, l2), ops::i32_ne(s_i32_1, 1114428i32)) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l8, host)?;
                                                                                    'blk_20: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i64_1 = vm.get_mapped_i64(g_map, 0usize)?;
                                                                                            s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
                                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l3, s_i64_1, s_i64_2, host)?;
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
                                                    l5 = ops::i32_eq(l7, 1114118i32);
                                                    l6 = ops::i32_add(l6, 1i32);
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
    vm.set_mapped_i32(g_map, 2usize, l4)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_3e7feb35c438(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l3, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l4, 1114367i32), ops::i32_eq(l4, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, l2, host)?;
                    l3 = s_i32_0;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l4, 1116689i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
                            l3 = s_i32_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l4, 1114382i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1114382i32, 1114383i32, host)?;
                                    l3 = s_i32_0;
                                } else {
                                    'blk_7: {
                                        if ops::i32_eq(l4, 1114372i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1114372i32, 1114373i32, host)?;
                                            l3 = s_i32_0;
                                        } else {
                                            'blk_8: {
                                                if ops::i32_eq(l4, 1114315i32) != 0 {
                                                    l3 = ops::i32_add(l3, 1i32);
                                                    'blk_9: {
                                                        'blk_10: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l3, l2) != 0 {
                                                                break 'blk_9;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l3, host)?;
                                                            l4 = s_i32_0;
                                                            l3 = ops::i32_add(l3, 1i32);
                                                            if ops::i32_eq(l4, 1114316i32) != 0 {
                                                                break 'blk_9;
                                                            }
                                                            continue 'blk_10;
                                                            break 'blk_10;
                                                        }
                                                    }
                                                } else {
                                                    l3 = ops::i32_add(l3, 1i32);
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
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_c0b6c9c1715a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l4, 1114367i32), ops::i32_eq(l4, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, l2, host)?;
                    l3 = s_i32_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l3, host)?;
                            l3 = s_i32_0;
                        } else {
                            'blk_5: {
                                if ops::i32_eq(l4, 1114382i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1114382i32, 1114383i32, host)?;
                                    l3 = s_i32_0;
                                } else {
                                    'blk_6: {
                                        if ops::i32_eq(l4, 1114372i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1114372i32, 1114373i32, host)?;
                                            l3 = s_i32_0;
                                        } else {
                                            'blk_7: {
                                                if ops::i32_eq(l4, 1114315i32) != 0 {
                                                    l3 = ops::i32_add(l3, 1i32);
                                                    'blk_8: {
                                                        'blk_9: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l3, l2) != 0 {
                                                                break 'blk_8;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                                                            l4 = s_i32_0;
                                                            l3 = ops::i32_add(l3, 1i32);
                                                            if ops::i32_eq(l4, 1114316i32) != 0 {
                                                                break 'blk_8;
                                                            }
                                                            continue 'blk_9;
                                                            break 'blk_9;
                                                        }
                                                    }
                                                } else {
                                                    'blk_10: {
                                                        if ops::i32_eq(l4, 1116315i32) != 0 {
                                                            l5 = ops::i32_add(l3, 2i32);
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
                                                            'blk_11: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                    l5 = s_i32_0;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l5, host)?;
                                                            l6 = s_i32_0;
                                                            'blk_12: {
                                                                if ops::i32_lt_u(l6, l2) != 0 {
                                                                    s_i32_0 = l6;
                                                                } else {
                                                                    s_i32_0 = l2;
                                                                }
                                                            }
                                                            l7 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, l7, host)?;
                                                            'blk_13: {
                                                                if s_i32_0 != 0 {
                                                                    return Ok(1i32);
                                                                }
                                                            }
                                                            l5 = l6;
                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
                                                            'blk_14: {
                                                                if ops::i32_and(ops::i32_lt_u(l5, l2), ops::i32_eq(s_i32_1, 1114382i32)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                                                    'blk_15: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                            l5 = s_i32_0;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            'blk_16: {
                                                                'blk_17: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l5, host)?;
                                                                    l5 = s_i32_0;
                                                                    if ops::i32_ge_u(l5, l2) != 0 {
                                                                        break 'blk_16;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
                                                                    l4 = s_i32_0;
                                                                    'blk_18: {
                                                                        if ops::i32_eq(l4, 1114386i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, ops::i32_add(l5, 1i32), host)?;
                                                                            l5 = s_i32_0;
                                                                        } else {
                                                                            if ops::i32_ne(l4, 1116317i32) != 0 {
                                                                                break 'blk_16;
                                                                            }
                                                                        }
                                                                    }
                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
                                                                    if ops::i32_or(ops::i32_ge_u(l5, l2), ops::i32_ne(s_i32_1, 1116317i32)) != 0 {
                                                                        break 'blk_16;
                                                                    }
                                                                    l5 = ops::i32_add(l5, 1i32);
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l5, host)?;
                                                                    l6 = s_i32_0;
                                                                    'blk_19: {
                                                                        if ops::i32_lt_u(l6, l2) != 0 {
                                                                            s_i32_0 = l6;
                                                                        } else {
                                                                            s_i32_0 = l2;
                                                                        }
                                                                    }
                                                                    l7 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, l7, host)?;
                                                                    'blk_20: {
                                                                        if s_i32_0 != 0 {
                                                                            return Ok(1i32);
                                                                        }
                                                                    }
                                                                    l5 = l6;
                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
                                                                    'blk_21: {
                                                                        if ops::i32_and(ops::i32_lt_u(l5, l2), ops::i32_eq(s_i32_1, 1114382i32)) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                                                            'blk_22: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                                    l5 = s_i32_0;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    continue 'blk_17;
                                                                    break 'blk_17;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1116315i32, 1116316i32, host)?;
                                                            l3 = s_i32_0;
                                                        } else {
                                                            'blk_23: {
                                                                if ops::i32_eq(l4, 1116352i32) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1116352i32, 1116353i32, host)?;
                                                                    l3 = s_i32_0;
                                                                } else {
                                                                    'blk_24: {
                                                                        if ops::i32_or(ops::i32_eq(l4, 1116311i32), ops::i32_eq(l4, 1116312i32)) != 0 {
                                                                            l5 = ops::i32_add(l3, 1i32);
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
                                                                            'blk_25: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                    l5 = s_i32_0;
                                                                                }
                                                                            }
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l5, host)?;
                                                                            l6 = s_i32_0;
                                                                            'blk_26: {
                                                                                if ops::i32_lt_u(l6, l2) != 0 {
                                                                                    s_i32_0 = l6;
                                                                                } else {
                                                                                    s_i32_0 = l2;
                                                                                }
                                                                            }
                                                                            l7 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, l7, host)?;
                                                                            'blk_27: {
                                                                                if s_i32_0 != 0 {
                                                                                    return Ok(1i32);
                                                                                }
                                                                            }
                                                                            l3 = l6;
                                                                        } else {
                                                                            'blk_28: {
                                                                                if ops::i32_eq(l4, 1116335i32) != 0 {
                                                                                    l5 = ops::i32_add(l3, 3i32);
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
                                                                                    'blk_29: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                            l5 = s_i32_0;
                                                                                        }
                                                                                    }
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, l5, host)?;
                                                                                    l6 = s_i32_0;
                                                                                    'blk_30: {
                                                                                        if ops::i32_lt_u(l6, l2) != 0 {
                                                                                            s_i32_0 = l6;
                                                                                        } else {
                                                                                            s_i32_0 = l2;
                                                                                        }
                                                                                    }
                                                                                    l7 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, l7, host)?;
                                                                                    'blk_31: {
                                                                                        if s_i32_0 != 0 {
                                                                                            return Ok(1i32);
                                                                                        }
                                                                                    }
                                                                                    l3 = l6;
                                                                                } else {
                                                                                    'blk_32: {
                                                                                        if ops::i32_eq(l4, 1116329i32) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1116329i32, 1116330i32, host)?;
                                                                                            l6 = s_i32_0;
                                                                                            'blk_33: {
                                                                                                if ops::i32_lt_u(l6, l2) != 0 {
                                                                                                    s_i32_0 = l6;
                                                                                                } else {
                                                                                                    s_i32_0 = l2;
                                                                                                }
                                                                                            }
                                                                                            l7 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l3, l7, host)?;
                                                                                            'blk_34: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    return Ok(1i32);
                                                                                                }
                                                                                            }
                                                                                            l3 = l6;
                                                                                        } else {
                                                                                            'blk_35: {
                                                                                                if ops::i32_eq(l4, 1116336i32) != 0 {
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1116336i32, 1116337i32, host)?;
                                                                                                    l6 = s_i32_0;
                                                                                                    'blk_36: {
                                                                                                        if ops::i32_lt_u(l6, l2) != 0 {
                                                                                                            s_i32_0 = l6;
                                                                                                        } else {
                                                                                                            s_i32_0 = l2;
                                                                                                        }
                                                                                                    }
                                                                                                    l7 = s_i32_0;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l3, l7, host)?;
                                                                                                    'blk_37: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            return Ok(1i32);
                                                                                                        }
                                                                                                    }
                                                                                                    l3 = l6;
                                                                                                } else {
                                                                                                    'blk_38: {
                                                                                                        if ops::i32_eq(l4, 1116342i32) != 0 {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l3, 1116342i32, 1116343i32, host)?;
                                                                                                            l6 = s_i32_0;
                                                                                                            'blk_39: {
                                                                                                                if ops::i32_lt_u(l6, l2) != 0 {
                                                                                                                    s_i32_0 = l6;
                                                                                                                } else {
                                                                                                                    s_i32_0 = l2;
                                                                                                                }
                                                                                                            }
                                                                                                            l7 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l3, l7, host)?;
                                                                                                            'blk_40: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    return Ok(1i32);
                                                                                                                }
                                                                                                            }
                                                                                                            l3 = l6;
                                                                                                        } else {
                                                                                                            l3 = ops::i32_add(l3, 1i32);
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
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_5c3607b4a970(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_eqz(l1), ops::i32_ne(s_i32_1, 1116315i32)) != 0 {
            return Ok(l0);
        }
    }
    l2 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(l0);
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    'blk_3: {
        if ops::i32_or(ops::i32_ge_u(l2, l1), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
            return Ok(l0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(l0);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l2 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
            l2 = s_i32_0;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l3 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l3, 1114386i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, ops::i32_add(l2, 1i32), host)?;
                    l2 = s_i32_0;
                } else {
                    if ops::i32_ne(l3, 1116317i32) != 0 {
                        break 'blk_5;
                    }
                }
            }
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            if ops::i32_or(ops::i32_ge_u(l2, l1), ops::i32_ne(s_i32_1, 1116317i32)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l2, 1i32), host)?;
            l2 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            'blk_8: {
                if ops::i32_or(ops::i32_ge_u(l2, l1), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
                    return Ok(l0);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(l0);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l2 = s_i32_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    'blk_10: {
        if ops::i32_or(ops::i32_ge_u(l2, l1), ops::i32_ne(s_i32_1, 1116318i32)) != 0 {
            return Ok(l0);
        }
    }
    l4 = l2;
    l5 = l4;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            if ops::i32_or(ops::i32_ge_u(l5, l1), ops::i32_ne(s_i32_1, 1116318i32)) != 0 {
                break 'blk_11;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l5, 1116318i32, 1116319i32, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l5, host)?;
            l5 = s_i32_0;
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l6, l0, 0i32, l4, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l6, l0, l5, l1, host)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_dfc63e6304b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    l4 = 0i32;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l6, 1114367i32), ops::i32_eq(l6, 1116351i32)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, l1, host)?;
                    l4 = s_i32_0;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l6, 1114315i32) != 0 {
                            l4 = ops::i32_add(l4, 1i32);
                            'blk_5: {
                                'blk_6: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l4, l1) != 0 {
                                        break 'blk_5;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                    l6 = s_i32_0;
                                    l4 = ops::i32_add(l4, 1i32);
                                    if ops::i32_eq(l6, 1114316i32) != 0 {
                                        break 'blk_5;
                                    }
                                    continue 'blk_6;
                                    break 'blk_6;
                                }
                            }
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                    l4 = s_i32_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l6, 1114372i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, 1114372i32, 1114373i32, host)?;
                                            l4 = s_i32_0;
                                        } else {
                                            'blk_9: {
                                                if ops::i32_eq(l6, 1114382i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, 1114382i32, 1114383i32, host)?;
                                                    l4 = s_i32_0;
                                                } else {
                                                    'blk_10: {
                                                        if ops::i32_eq(l6, 1116315i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l4, 1116315i32, 1116316i32, host)?;
                                                            l7 = s_i32_0;
                                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l2, l0, l3, l4, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l4, l7, host)?;
                                                            l8 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
                                                            l9 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l9, host)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l8, host)?;
                                                            'blk_11: {
                                                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                                    l5 = 1i32;
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, l9, host)?;
                                                            l3 = l7;
                                                            l4 = l7;
                                                        } else {
                                                            l4 = ops::i32_add(l4, 1i32);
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
    'blk_12: {
        if ops::i32_eqz(l5) != 0 {
            return Ok(l0);
        }
    }
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l2, l0, l3, l1, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_c68f44f3b596(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
    l6 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 0i32, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_lt_u(l6, 3i32), ops::i32_ne(s_i32_1, 1116352i32)) != 0 {
            return Ok(l4);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, ops::i32_sub(l6, 1i32), host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1116353i32) != 0 {
            return Ok(l4);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 1i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l7, host)?;
    l8 = s_i32_0;
    l9 = ops::i32_sub(l6, 1i32);
    'blk_3: {
        if ops::i32_gt_u(l8, l9) != 0 {
            return Ok(l4);
        }
    }
    l10 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    'blk_4: {
        if ops::i32_or(ops::i32_eqz(l10), ops::i32_eqz(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 24i32, host)?;
            l10 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 95i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 95i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 100i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 99i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 95i32, host)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l10, l0, l1, host)?;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, ops::i32_add(l6, 16i32), host)?;
    l11 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, 1116315i32, host)?;
    s_i32_0 = l11;
    'blk_5: {
        if l2 != 0 {
            s_i32_1 = 1114629i32;
        } else {
            s_i32_1 = 1114630i32;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 11usize, l11, l0, l1, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l11, l5, l7, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l11, l10, host)?;
    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l11, l5, l8, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, 1116316i32, host)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_37181809b870(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(l0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 1116311i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            l3 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, 1116312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l3, l0, 1i32, l1, host)?;
            return Ok(l3);
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, host)?;
    s_i32_1 = ops::i32_and(ops::i32_eq(s_i32_1, 1114630i32), ops::i32_or(ops::i32_or(ops::i32_eq(l2, 1116315i32), ops::i32_eq(l2, 1116329i32)), ops::i32_or(ops::i32_eq(l2, 1116335i32), ops::i32_or(ops::i32_eq(l2, 1116336i32), ops::i32_eq(l2, 1116342i32)))));
    'blk_3: {
        if ops::i32_and(ops::i32_gt_u(l1, 1i32), s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            l3 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, 1114629i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l3, l0, 2i32, l1, host)?;
            return Ok(l3);
        }
    }
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_a6eee2dc3299(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i32_gt_u(s_i32_0, 0i32);
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            l6 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l6, host)?;
            if ops::i32_or(ops::i32_ge_u(l6, l4), ops::i32_ne(s_i32_1, 1116307i32)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, l6, 1116307i32, 1116308i32, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_3: {
                if l5 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, 1i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l1, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    l9 = 1i32;
                                }
                            }
                        }
                    }
                }
            }
            'blk_6: {
                if ops::i32_eqz(l9) != 0 {
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l2, host)?;
                    l12 = s_i32_0;
                    l11 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l11, l12) != 0 {
                                break 'blk_7;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l2, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l8, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l10 = 1i32;
                                    break 'blk_7;
                                }
                            }
                            l11 = ops::i32_add(l11, 1i32);
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    'blk_10: {
                        if ops::i32_eqz(l10) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l2, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l3, l8, host)?;
                        }
                    }
                }
            }
            l6 = l7;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_61de03433f88(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(s_i32_0, ops::i32_add(s_i32_1, 32i32)), host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1116304i32, host)?;
    'blk_1: {
        if l0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1116306i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, 0i32, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
        } else {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1114428i32, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, 1116305i32, host)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_64c27fa78836(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l3, 115i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l3, 116i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l3, 101i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l3, 112i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l4, 105i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l4, 110i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l4, 112i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l4, 117i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l4, 116i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116304i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1114428i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116315i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1114630i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1114428i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116688i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 2228427i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116317i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116688i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 2228427i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116323i32, host)?;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l2, l0, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116314i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1114428i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116324i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, 1116305i32, host)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_05ab757991fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 256i32, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 256i32, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, 64i32) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            ops::i32_store(vm, 0, ops::i32_add(l0, ops::i32_shl(l2, 2i32)), 0u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            ops::i32_store(vm, 0, ops::i32_add(l1, ops::i32_shl(l2, 2i32)), 0u32, s_i32_1)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    vm.set_mapped_i32(g_map, 1usize, l1)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_92614dd50239(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    l3 = -3750763034362895579i64;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
            l3 = ops::i64_mul(ops::i64_xor(l3, s_i64_1), 1099511628211i64);
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l3 = ops::i64_mul(ops::i64_xor(l3, s_i64_1), 1099511628211i64);
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(ops::i32_wrap_i64(ops::i64_xor(l3, ops::i64_shr_u(l3, 32i64))));
    }

    #[inline(never)]
    pub fn f_431ade604b94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(s_i32_0, 4i32), host)?;
            l1 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1116050i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114753i32, host)?;
            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
            dispatch.call_p_i32_i64_i64_i32_ret_void(vm, c_map, 3usize, l1, s_i64_1, 0i64, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l0, host)?;
        } else {
            l1 = l0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    l2 = s_i32_0;
    l3 = ops::i32_and(l2, 63i32);
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l3, 2i32)), 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_1, l1, host)?;
            'blk_4: {
                if ops::i32_and(ops::i32_eq(s_i32_0, l2), s_i32_1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                    return Ok(s_i32_0);
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
    ops::i32_store(vm, 0, 8i32, 0u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    vm.enter_call()?;
    let __call_res = { vm.sync_fast_budget(); let __cap_res = host.request_capability(vm); vm.rearm_fast_budget(); __cap_res };
    vm.exit_call();
    __call_res?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l9, l10, host)?;
    l11 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l11) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 11usize, 12i32, 4909054854244099169i64, 1179935556i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l11, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l11, 0i32, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l11, 0i32, host)?;
    'blk_6: {
        if ops::i32_and(ops::i32_eq(s_i32_0, 1i32), ops::i32_or(ops::i32_eq(s_i32_1, 1116067i32), ops::i32_eq(s_i32_2, 1114726i32))) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 11usize, 14i32, 2337475284979638610i64, 110386723317092i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l11, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    vm.set_mapped_i32(g_map, 3usize, l11)?;
                }
            }
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l2)?;
    ops::i32_store(vm, 0, l7, 4u32, l1)?;
    ops::i32_store(vm, 0, l7, 8u32, l11)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l4, l7, host)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_fe24ac9c6c03(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4i32, host)?;
    l0 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1116073i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114753i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 1114712i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(-1i64);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, 0i32, host)?;
    'blk_2: {
        if ops::i32_and(ops::i32_eq(s_i32_0, 1i32), ops::i32_eq(s_i32_1, 1114428i32)) != 0 {
            return Ok(0i64);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, 0i32, host)?;
    'blk_3: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 2i32), ops::i32_ne(s_i32_1, 1114753i32)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, 13i32, 7310575259401609538i64, 461480488306i64, host)?;
            return Ok(-1i64);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l1, 1i32, host)?;
    return Ok(s_i64_0);
    }

    #[inline(never)]
    pub fn f_4a9fda3d8dac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1116073i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1114729i32, host)?;
    dispatch.call_p_i32_i64_i64_i32_ret_void(vm, c_map, 2usize, l1, l0, 0i64, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1114712i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 1114730i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(2i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 0i32, host)?;
    'blk_2: {
        if ops::i32_and(ops::i32_eq(s_i32_0, 1i32), ops::i32_eq(s_i32_1, 1114428i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, 0i32, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, 12i32, 7306087014282322242i64, 1953066016i64, host)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    'blk_4: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 1114376i32), ops::i32_ne(s_i32_1, s_i32_2)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, 12i32, 7306087014282322242i64, 1953066016i64, host)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_45fcf68d9292(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            return Ok(s_i32_0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_add(s_i32_0, 4i32), host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1116073i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114729i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114712i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 1114730i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 0i32, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, ops::i32_sub(l3, 1i32), host)?;
    'blk_3: {
        if ops::i32_or(ops::i32_lt_u(l3, 2i32), ops::i32_or(ops::i32_ne(s_i32_1, 1114422i32), ops::i32_ne(s_i32_2, 1114423i32))) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, 14i32, 27435448471413058i64, 32777993921262691i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l6 = s_i32_0;
    l5 = 1i32;
    l4 = ops::i32_sub(l3, 1i32);
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, l5, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, 14i32, 27435448471413058i64, 32777993921262691i64, host)?;
                    return Ok(0i32);
                }
            }
            s_i64_1 = vm.get_mapped_i64(g_map, 0usize)?;
            s_i64_2 = vm.get_mapped_i64(g_map, 1usize)?;
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l6, s_i64_1, s_i64_2, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            'blk_7: {
                if ops::i32_lt_u(l5, l4) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l5, host)?;
                    'blk_8: {
                        if ops::i32_ne(s_i32_0, 1114424i32) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, 14i32, 27435448471413058i64, 32777993921262691i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    l5 = ops::i32_add(l5, 1i32);
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_aaf49ed61524(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l5 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(ops::i32_shl(l5, 1i32), 12i32), host)?;
            l4 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1116073i32, host)?;
            'blk_3: {
                if l2 != 0 {
                    dispatch.call_p_i32_i64_i64_i32_ret_void(vm, c_map, 4usize, l4, l3, 0i64, 0i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114428i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114118i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 2228423i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114255i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114239i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114119i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114422i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114752i32, host)?;
            l6 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_4;
                    }
                    'blk_6: {
                        if ops::i32_gt_u(l6, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114424i32, host)?;
                        }
                    }
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l6, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l0, l6, host)?;
                    dispatch.call_p_i32_i64_i64_i32_ret_void(vm, c_map, 4usize, l4, s_i64_1, s_i64_2, 1i32, host)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, 1114423i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
            l7 = s_i32_0;
            'blk_7: {
                if ops::i32_eqz(l7) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, 0i32, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, ops::i32_sub(l8, 1i32), host)?;
            'blk_8: {
                if ops::i32_or(ops::i32_lt_u(l8, 2i32), ops::i32_or(ops::i32_ne(s_i32_1, 1114422i32), ops::i32_ne(s_i32_2, 1114423i32))) != 0 {
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                    return Ok(0i32);
                }
            }
            l10 = 1i32;
            l9 = ops::i32_sub(l8, 1i32);
            l11 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l10, host)?;
                    'blk_11: {
                        if ops::i32_ne(s_i32_0, 1114729i32) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l7, l10, host)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    s_i64_0 = vm.get_mapped_i64(g_map, 0usize)?;
                    l12 = s_i64_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l7, l10, host)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    'blk_14: {
                        if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l10 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l10, host)?;
                    'blk_15: {
                        if ops::i32_or(ops::i32_ge_u(l10, l9), ops::i32_ne(s_i32_1, 1114730i32)) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                            return Ok(0i32);
                        }
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i64_store(vm, 0, l13, 0u32, l12)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    ops::i32_store(vm, 0, l13, 8u32, s_i32_1)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l1, l13, host)?;
                    l2 = 1i32;
                    l3 = l12;
                    l11 = ops::i32_add(l11, 1i32);
                    'blk_16: {
                        if ops::i32_lt_u(l10, l9) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l10, host)?;
                            'blk_17: {
                                if ops::i32_ne(s_i32_0, 1114424i32) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 8391173058091835714i64, 1936158313i64, host)?;
                                    return Ok(0i32);
                                }
                            }
                            l10 = ops::i32_add(l10, 1i32);
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            if ops::i32_lt_u(l11, 1024i32) != 0 {
                break 'blk_1;
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_b3b10d8aab81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    s_i64_2 = vm.get_mapped_i64(g_map, 2usize)?;
    'blk_2: {
        if ops::i32_or(s_i32_0, ops::i32_or(ops::i64_ne(s_i64_1, 0i64), ops::i64_gt_u(s_i64_2, 67108863i64))) != 0 {
            return Ok(0i32);
        }
    }
    s_i64_0 = vm.get_mapped_i64(g_map, 2usize)?;
    l2 = ops::i32_wrap_i64(s_i64_0);
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l3, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i64_1 = vm.get_mapped_i64(g_map, 2usize)?;
    ops::i64_store(vm, 0, l1, 8u32, s_i64_1)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    ops::i64_store(vm, 0, l1, 16u32, s_i64_1)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l3, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_5: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            return Ok(0i32);
        }
    }
    ops::i32_store(vm, 0, l1, 0u32, l2)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 2usize)?;
    ops::i64_store(vm, 0, l1, 24u32, s_i64_1)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    ops::i64_store(vm, 0, l1, 32u32, s_i64_1)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_de8df551b686(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 40i32, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
            return Ok(ops::i32_eq(s_i32_0, 1114696i32));
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, 0i32, host)?;
    'blk_2: {
        if ops::i32_and(ops::i32_ge_u(s_i32_0, 5i32), ops::i32_eq(s_i32_1, 1114750i32)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                    'blk_4: {
                        if ops::i32_and(ops::i32_eqz(s_i32_0), ops::i64_eqz(s_i64_1)) != 0 {
                            s_i64_0 = vm.get_mapped_i64(g_map, 2usize)?;
                            return Ok(ops::i64_eq(s_i64_0, 1114696i64));
                        }
                    }
                }
            }
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_4ac27221b780(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    l1 = ops::i32_and(ops::i32_wrap_i64(l0), 63i32);
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l1, 2i32)), 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 0u32)?;
            'blk_3: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    return Ok(s_i32_0);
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
    pub fn f_cee95b33705d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    l2 = ops::i32_and(ops::i32_wrap_i64(l0), 63i32);
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(l2, 2i32)), 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l5, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    ops::i32_store(vm, 0, l6, 8u32, l1)?;
                    return Ok(());
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l0)?;
    ops::i32_store(vm, 0, l6, 8u32, l1)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_9642c4e2a125(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_or(ops::i32_eq(l1, 1i32), ops::i32_eq(l1, 3i32)) != 0 {
            return Ok(1i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 3i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l0, host)?;
    l2 = s_i32_0;
    'blk_3: {
        if ops::i32_eq(l2, 2i32) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_4: {
        if ops::i32_eqz(l2) != 0 {
            dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 2i32, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, 1114703i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l4, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l5 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l5) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
            l9 = s_i64_0;
            'blk_8: {
                if ops::i64_ne(l9, l0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l10, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            s_i64_1 = ops::i64_load(vm, 0, l10, 32u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l10, 24u32)?;
                            'blk_10: {
                                if ops::i32_and(ops::i32_eq(s_i32_0, 1114703i32), ops::i32_and(ops::i64_eqz(s_i64_1), ops::i64_eq(s_i64_2, l0))) != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_9642c4e2a125(vm, dispatch, g_map, c_map, l9, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l11 = s_i32_0;
                                    'blk_11: {
                                        if ops::i32_lt_s(l11, 0i32) != 0 {
                                            return Ok(-1i32);
                                        }
                                    }
                                    'blk_12: {
                                        if l11 != 0 {
                                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 2i32, host)?;
                                            return Ok(0i32);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, 1114704i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l4, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l5 = s_i32_0;
    'blk_13: {
        if ops::i32_eqz(l5) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_14;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l7, host)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
            l9 = s_i64_0;
            'blk_16: {
                if ops::i64_ne(l9, l0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l10, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            s_i64_1 = ops::i64_load(vm, 0, l10, 16u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l10, 8u32)?;
                            s_i32_1 = ops::i32_and(ops::i64_eqz(s_i64_1), ops::i64_eq(s_i64_2, 1114727i64));
                            s_i64_2 = ops::i64_load(vm, 0, l10, 32u32)?;
                            s_i64_3 = ops::i64_load(vm, 0, l10, 24u32)?;
                            'blk_18: {
                                if ops::i32_and(ops::i32_eq(s_i32_0, 1114704i32), ops::i32_and(s_i32_1, ops::i32_and(ops::i64_eqz(s_i64_2), ops::i64_eq(s_i64_3, l0)))) != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_9642c4e2a125(vm, dispatch, g_map, c_map, l9, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l11 = s_i32_0;
                                    'blk_19: {
                                        if ops::i32_lt_s(l11, 0i32) != 0 {
                                            return Ok(-1i32);
                                        }
                                    }
                                    'blk_20: {
                                        if l11 != 0 {
                                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 2i32, host)?;
                                            return Ok(0i32);
                                        }
                                    }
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, l10, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            l13 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
            l14 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 24u32)?;
            l15 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 32u32)?;
            l16 = s_i64_0;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l13, l14, host)?;
            'blk_22: {
                if ops::i32_and(ops::i32_eq(l12, 1114722i32), s_i32_1) != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_9642c4e2a125(vm, dispatch, g_map, c_map, l13, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l11 = s_i32_0;
                    'blk_23: {
                        if ops::i32_lt_s(l11, 0i32) != 0 {
                            return Ok(-1i32);
                        }
                    }
                    'blk_24: {
                        if ops::i32_eqz(l11) != 0 {
                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 2i32, host)?;
                            return Ok(0i32);
                        }
                    }
                } else {
                    s_i32_2 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l13, l14, host)?;
                    'blk_25: {
                        if ops::i32_and(ops::i32_eq(l12, 1114696i32), ops::i32_and(ops::i32_and(ops::i64_eqz(l16), ops::i64_eq(l15, 1114682i64)), s_i32_2)) != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l13, host)?;
                            l2 = s_i32_0;
                            'blk_26: {
                                if ops::i32_eq(l2, 2i32) != 0 {
                                    return Ok(-1i32);
                                }
                            }
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
                            'blk_27: {
                                if ops::i32_and(ops::i32_eq(l2, 1i32), s_i32_1) != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_9642c4e2a125(vm, dispatch, g_map, c_map, l13, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l11 = s_i32_0;
                                    'blk_28: {
                                        if ops::i32_lt_s(l11, 0i32) != 0 {
                                            return Ok(-1i32);
                                        }
                                    }
                                    'blk_29: {
                                        if ops::i32_eqz(l11) != 0 {
                                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 2i32, host)?;
                                            return Ok(0i32);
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
    dispatch.call_p_i64_i32_ret_void(vm, c_map, 1usize, l0, 1i32, host)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_2aaf78cddc58(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_s(l1, 0i32) != 0 {
            return Ok(2i32);
        }
    }
    'blk_2: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_9f467627981a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_13188cb9b341(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_lt_u(l1, 2i32), ops::i32_ne(s_i32_1, 1114372i32)) != 0 {
            return Ok(0i32);
        }
    }
    l2 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l3 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l3, 1114367i32) != 0 {
                    l2 = ops::i32_add(l2, 2i32);
                    'blk_5: {
                        if ops::i32_gt_u(l2, l1) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_6: {
                        if ops::i32_eq(l3, 1114373i32) != 0 {
                            return Ok(ops::i32_eq(ops::i32_add(l2, 1i32), l1));
                        }
                    }
                    l2 = ops::i32_add(l2, 1i32);
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_6619a6d54b75(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l1, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_or(ops::i32_eq(l2, 1114358i32), ops::i32_eq(l2, 1114359i32)) != 0 {
            l3 = 1114360i32;
        } else {
            'blk_3: {
                if ops::i32_or(ops::i32_eq(l2, 1114361i32), ops::i32_eq(l2, 1114362i32)) != 0 {
                    l3 = 1114363i32;
                } else {
                    return Ok(0i32);
                }
            }
        }
    }
    l4 = 1i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l1) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            l2 = s_i32_0;
            'blk_6: {
                if ops::i32_eq(l2, 1114367i32) != 0 {
                    l4 = ops::i32_add(l4, 2i32);
                    'blk_7: {
                        if ops::i32_gt_u(l4, l1) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_8: {
                        if ops::i32_eq(l2, l3) != 0 {
                            return Ok(ops::i32_eq(ops::i32_add(l4, 1i32), l1));
                        }
                    }
                    l4 = ops::i32_add(l4, 1i32);
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_6d91d96c450f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    'blk_1: {
        if ops::i32_or(ops::i32_lt_u(l1, 3i32), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
            return Ok(0i32);
        }
    }
    l2 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l3 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l3, 1114367i32) != 0 {
                    l2 = ops::i32_add(l2, 2i32);
                    'blk_5: {
                        if ops::i32_gt_u(l2, l1) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_6: {
                        if ops::i32_eq(l3, 1114383i32) != 0 {
                            return Ok(ops::i32_eq(ops::i32_add(l2, 1i32), l1));
                        }
                    }
                    'blk_7: {
                        if ops::i32_eq(l3, 1114382i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    l2 = ops::i32_add(l2, 1i32);
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_06330d20f7f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    l2 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 1usize, l0, l2, host)?;
            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            'blk_4: {
                if ops::i32_or(ops::i64_ne(s_i64_0, 0i64), ops::i64_ge_u(s_i64_1, 1114112i64)) != 0 {
                    return Ok(0i32);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_c2c998a8cb68(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l1, 5i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 2i32, host)?;
    'blk_2: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 1114372i32), ops::i32_or(ops::i32_ne(s_i32_1, 1114374i32), ops::i32_ne(s_i32_2, 1114392i32))) != 0 {
            return Ok(0i32);
        }
    }
    l2 = 3i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l3 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l3, 1114367i32) != 0 {
                    l2 = ops::i32_add(l2, 2i32);
                    'blk_6: {
                        if ops::i32_gt_u(l2, l1) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l3, 1114373i32) != 0 {
                            return Ok(ops::i32_eq(ops::i32_add(l2, 1i32), l1));
                        }
                    }
                    l2 = ops::i32_add(l2, 1i32);
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_95e09610b16c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1116039i32) != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_8018d7e56148(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l3 = s_i32_0;
            'blk_3: {
                if ops::i32_and(ops::i32_ge_s(l3, 1114759i32), ops::i32_le_s(l3, 1116040i32)) != 0 {
                    return Ok(1i32);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_7f28941f43f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 0i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_or(ops::i32_or(ops::i32_or(ops::i32_eq(l2, 1116304i32), ops::i32_eq(l2, 1116333i32)), ops::i32_or(ops::i32_eq(l2, 1116315i32), ops::i32_eq(l2, 1116352i32))), ops::i32_or(ops::i32_or(ops::i32_eq(l2, 1116329i32), ops::i32_eq(l2, 1116335i32)), ops::i32_or(ops::i32_or(ops::i32_eq(l2, 1116336i32), ops::i32_eq(l2, 1116342i32)), ops::i32_or(ops::i32_eq(l2, 1116311i32), ops::i32_eq(l2, 1116312i32)))));
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_262814c81028(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, 1114367i32) != 0 {
                    l4 = ops::i32_add(l4, 2i32);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l5, l3) != 0 {
                            return Ok(l4);
                        }
                    }
                    l4 = ops::i32_add(l4, 1i32);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_0a4e25174737(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l4 = 1i32;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_or(ops::i32_ge_u(l5, l2), ops::i32_eqz(l4)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 1114367i32) != 0 {
                    l5 = ops::i32_add(l5, 2i32);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l6, 1114374i32) != 0 {
                            l4 = ops::i32_add(l4, 1i32);
                        } else {
                            'blk_5: {
                                if ops::i32_eq(l6, 1114375i32) != 0 {
                                    l4 = ops::i32_sub(l4, 1i32);
                                    'blk_6: {
                                        if ops::i32_eqz(l4) != 0 {
                                            return Ok(l5);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l5 = ops::i32_add(l5, 1i32);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_f2b51efa0696(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 1116351i32) != 0 {
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l5, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l5, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                    'blk_4: {
                        if ops::i32_lt_u(ops::i32_add(l5, 1i32), l3) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l5, 1i32), host)?;
                            l7 = s_i32_0;
                            'blk_5: {
                                if ops::i32_and(ops::i32_eq(l7, 1114367i32), ops::i32_lt_u(ops::i32_add(l5, 2i32), l3)) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, 1114367i32, host)?;
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l5, 2i32), host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l5, 2i32), host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                                    l5 = ops::i32_add(l5, 3i32);
                                } else {
                                    'blk_6: {
                                        if ops::i32_eq(l7, l1) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, 1114367i32, host)?;
                                        }
                                    }
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l5, 1i32), host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l5, 1i32), host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                                    l5 = ops::i32_add(l5, 2i32);
                                }
                            }
                        } else {
                            l5 = ops::i32_add(l5, 1i32);
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l6, 1114367i32) != 0 {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l5, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l5, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                            'blk_8: {
                                if ops::i32_lt_u(ops::i32_add(l5, 1i32), l3) != 0 {
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, ops::i32_add(l5, 1i32), host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l5, 1i32), host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                                    l5 = ops::i32_add(l5, 2i32);
                                } else {
                                    l5 = ops::i32_add(l5, 1i32);
                                }
                            }
                        } else {
                            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
                            l8 = ops::i32_or(ops::i32_eq(l6, l1), ops::i32_and(l2, ops::i32_and(ops::i32_eqz(l5), ops::i32_or(ops::i32_ge_s(s_i32_3, 0i32), ops::i32_eq(l6, 1114374i32)))));
                            'blk_9: {
                                if l8 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, 1114367i32, host)?;
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l0, l5, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l5, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 5usize, l4, s_i64_1, s_i64_2, host)?;
                            l5 = ops::i32_add(l5, 1i32);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_d51383e081a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.set_mapped_i32(g_map, 0usize, l0)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l5 = s_i32_0;
            'blk_4: {
                if ops::i32_or(ops::i32_eq(l5, 1114367i32), ops::i32_eq(l5, 1116351i32)) != 0 {
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                    'blk_5: {
                        if ops::i32_lt_u(ops::i32_add(l4, 1i32), l2) != 0 {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l4, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i32_add(l4, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 2i32);
                        } else {
                            l4 = ops::i32_add(l4, 1i32);
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                            l6 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l6, 0i64, host)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l7, 1114372i32, host)?;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l7, l6, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l7, 1114373i32, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l7, l1, host)?;
                                    l8 = s_i32_0;
                                    'blk_8: {
                                        if ops::i32_eq(l8, 2i32) != 0 {
                                            return Ok(2i32);
                                        }
                                    }
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_1, 0i32, host)?;
                                    'blk_9: {
                                        if ops::i32_and(ops::i32_eq(l8, 1i32), s_i32_1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l3, s_i32_1, host)?;
                                            l4 = ops::i32_add(l4, 1i32);
                                        } else {
                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                            l4 = ops::i32_add(l4, 1i32);
                                        }
                                    }
                                } else {
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                    l4 = ops::i32_add(l4, 1i32);
                                }
                            }
                        } else {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                            l4 = ops::i32_add(l4, 1i32);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_f37193ec31e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, l1, l0, 0i64, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_ne(l4, 1i32) != 0 {
            return Ok(l4);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 0i32, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_or(ops::i32_and(ops::i32_ge_s(l6, 1114696i32), ops::i32_le_s(l6, 1114705i32)), ops::i32_or(ops::i32_or(ops::i32_eq(l6, 1114722i32), ops::i32_eq(l6, 1114739i32)), ops::i32_or(ops::i32_eq(l6, 1114750i32), ops::i32_or(ops::i32_eq(l6, 1114757i32), ops::i32_eq(l6, 1114758i32)))));
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l5, host)?;
    l8 = s_i32_0;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l9 = ops::i32_and(ops::i32_eqz(l7), ops::i32_and(ops::i32_eqz(l8), ops::i32_and(ops::i32_eqz(s_i32_2), ops::i32_and(ops::i32_eqz(s_i32_3), ops::i32_and(ops::i32_eqz(s_i32_4), ops::i32_eqz(s_i32_5))))));
    'blk_4: {
        if ops::i32_eqz(l9) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, ops::i32_add(s_i32_0, 2i32), host)?;
    l10 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l10, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l5, l10, host)?;
    l4 = s_i32_0;
    'blk_5: {
        if ops::i32_eq(l4, 2i32) != 0 {
            return Ok(2i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l2, l3, host)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_026efca2450e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 0usize, l1, l0, 0i64, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(0i32);
        }
    }
    l4 = ops::i32_or(ops::i32_or(ops::i32_eq(l3, 1114696i32), ops::i32_eq(l3, 1114698i32)), ops::i32_or(ops::i32_eq(l3, 1114722i32), ops::i32_eq(l3, 1114758i32)));
    'blk_2: {
        if ops::i32_and(l2, ops::i32_or(ops::i32_eq(l3, 1114728i32), l4)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    l5 = s_i32_0;
    'blk_3: {
        if ops::i32_ne(l5, 1i32) != 0 {
            return Ok(l5);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
    s_i32_0 = ops::i32_or(s_i32_0, s_i32_1);
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
    'blk_4: {
        if ops::i32_eqz(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2))) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, ops::i32_add(s_i32_0, 2i32), host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, l1, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l7, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, l7, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_325569c755ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.set_mapped_i32(g_map, 0usize, l0)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(l2, 64i32), host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = 0i32;
    l6 = 0i32;
    l7 = 0i32;
    l8 = 0i32;
    l9 = 0i32;
    l10 = 0i32;
    l11 = -1i32;
    l12 = 0i32;
    l13 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
            l14 = s_i32_0;
            'blk_4: {
                if ops::i32_or(ops::i32_eq(l14, 1114367i32), ops::i32_eq(l14, 1116351i32)) != 0 {
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                    'blk_5: {
                        if ops::i32_lt_u(ops::i32_add(l13, 1i32), l2) != 0 {
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i32_add(l13, 1i32), host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i32_add(l13, 1i32), host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l13, 1i32), host)?;
                            l11 = s_i32_0;
                            l12 = 1i32;
                            l13 = ops::i32_add(l13, 2i32);
                        } else {
                            l11 = l14;
                            l12 = 1i32;
                            l13 = ops::i32_add(l13, 1i32);
                        }
                    }
                    'blk_6: {
                        if l6 != 0 {
                            l8 = 1i32;
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_or(l4, ops::i32_or(l6, l9)) != 0 {
                            'blk_8: {
                                if l4 != 0 {
                                    s_i32_0 = l5;
                                } else {
                                    'blk_9: {
                                        if l6 != 0 {
                                            s_i32_0 = 1114383i32;
                                        } else {
                                            s_i32_0 = 1114373i32;
                                        }
                                    }
                                }
                            }
                            l15 = s_i32_0;
                            'blk_10: {
                                if ops::i32_eq(l14, l15) != 0 {
                                    l4 = 0i32;
                                    l6 = 0i32;
                                    l7 = 0i32;
                                    l8 = 0i32;
                                    l9 = 0i32;
                                    l10 = 0i32;
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                    l11 = l14;
                                    l12 = 1i32;
                                    l13 = ops::i32_add(l13, 1i32);
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l13, host)?;
                                    'blk_11: {
                                        if ops::i32_and(ops::i32_or(l4, ops::i32_or(l6, ops::i32_eqz(l10))), ops::i32_and(s_i32_1, ops::i32_or(ops::i32_eqz(l9), ops::i32_or(ops::i32_eqz(l12), ops::i32_and(ops::i32_ne(l11, 1114728i32), ops::i32_ne(l11, 1114752i32)))))) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                            s_i32_0 = dispatch.call_p_i64_i32_i32_i32_ret_i32(vm, c_map, 8usize, s_i64_0, l1, l15, ops::i32_and(l6, ops::i32_and(ops::i32_eqz(l7), ops::i32_eqz(l8))), host)?;
                                            l21 = s_i32_0;
                                            'blk_12: {
                                                if ops::i32_eq(l21, 2i32) != 0 {
                                                    return Ok(2i32);
                                                }
                                            }
                                            'blk_13: {
                                                if ops::i32_eq(l21, 1i32) != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                    'blk_14: {
                                                        if l6 != 0 {
                                                            l8 = 1i32;
                                                        }
                                                    }
                                                    l11 = -1i32;
                                                    l12 = 1i32;
                                                    l13 = ops::i32_add(l13, 1i32);
                                                } else {
                                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                                    'blk_15: {
                                                        if l6 != 0 {
                                                            l8 = 1i32;
                                                        }
                                                    }
                                                    l11 = l14;
                                                    l12 = 1i32;
                                                    l13 = ops::i32_add(l13, 1i32);
                                                }
                                            }
                                        } else {
                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                            'blk_16: {
                                                if l6 != 0 {
                                                    l8 = 1i32;
                                                }
                                            }
                                            l11 = l14;
                                            l12 = 1i32;
                                            l13 = ops::i32_add(l13, 1i32);
                                        }
                                    }
                                }
                            }
                        } else {
                            'blk_17: {
                                if ops::i32_or(ops::i32_eq(l14, 1114358i32), ops::i32_eq(l14, 1114359i32)) != 0 {
                                    l4 = 1i32;
                                    l5 = 1114360i32;
                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                    l11 = l14;
                                    l12 = 1i32;
                                    l13 = ops::i32_add(l13, 1i32);
                                } else {
                                    'blk_18: {
                                        if ops::i32_or(ops::i32_eq(l14, 1114361i32), ops::i32_eq(l14, 1114362i32)) != 0 {
                                            l4 = 1i32;
                                            l5 = 1114363i32;
                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                            l11 = l14;
                                            l12 = 1i32;
                                            l13 = ops::i32_add(l13, 1i32);
                                        } else {
                                            'blk_19: {
                                                if ops::i32_eq(l14, 1114382i32) != 0 {
                                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                                    l6 = 1i32;
                                                    l7 = 0i32;
                                                    l8 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, ops::i32_add(l13, 1i32), l2, 1114383i32, host)?;
                                                    l16 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l0, ops::i32_add(l13, 1i32), host)?;
                                                    'blk_20: {
                                                        if ops::i32_and(ops::i32_lt_u(l16, l2), ops::i32_and(ops::i32_ge_s(s_i32_1, 0i32), ops::i32_lt_u(ops::i32_add(l13, 2i32), l16))) != 0 {
                                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l3, l0, ops::i32_add(l13, 1i32), ops::i32_add(l13, 2i32), host)?;
                                                            l7 = 1i32;
                                                            l11 = -1i32;
                                                            l12 = 1i32;
                                                            l13 = ops::i32_add(l13, 2i32);
                                                        } else {
                                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l13, 1i32), host)?;
                                                            'blk_21: {
                                                                if ops::i32_and(ops::i32_lt_u(l16, l2), ops::i32_eq(s_i32_1, 1114374i32)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, ops::i32_add(l13, 2i32), l16, l2, host)?;
                                                                    l17 = s_i32_0;
                                                                    'blk_22: {
                                                                        if ops::i32_lt_u(ops::i32_add(l17, 1i32), l16) != 0 {
                                                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l3, l0, ops::i32_add(l13, 1i32), ops::i32_add(l17, 1i32), host)?;
                                                                            l7 = 1i32;
                                                                            l11 = 1114375i32;
                                                                            l12 = 1i32;
                                                                            l13 = ops::i32_add(l17, 1i32);
                                                                        } else {
                                                                            l11 = l14;
                                                                            l12 = 1i32;
                                                                            l13 = ops::i32_add(l13, 1i32);
                                                                        }
                                                                    }
                                                                } else {
                                                                    l11 = l14;
                                                                    l12 = 1i32;
                                                                    l13 = ops::i32_add(l13, 1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'blk_23: {
                                                        if ops::i32_eq(l14, 1114372i32) != 0 {
                                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l13, 1i32), host)?;
                                                            l18 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l13, 2i32), host)?;
                                                            l19 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, ops::i32_add(l13, 3i32), host)?;
                                                            l20 = s_i32_0;
                                                            'blk_24: {
                                                                if ops::i32_eqz(ops::i32_and(ops::i32_eq(l18, 1114374i32), ops::i32_eq(l19, 1114392i32))) != 0 {
                                                                    l9 = 1i32;
                                                                    l10 = ops::i32_or(ops::i32_eq(l18, 1114752i32), ops::i32_and(ops::i32_eq(l18, 1114374i32), ops::i32_or(ops::i32_eq(l19, 1114752i32), ops::i32_and(ops::i32_eq(l19, 1114422i32), ops::i32_eq(l20, 1114752i32)))));
                                                                    'blk_25: {
                                                                        if ops::i32_and(ops::i32_eqz(l10), ops::i32_eq(l18, 1114374i32)) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, ops::i32_add(l13, 1i32), l2, 1114373i32, host)?;
                                                                            l16 = s_i32_0;
                                                                            'blk_26: {
                                                                                if ops::i32_lt_u(l16, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, ops::i32_add(l13, 2i32), l16, l2, host)?;
                                                                                    l17 = s_i32_0;
                                                                                    'blk_27: {
                                                                                        if ops::i32_lt_u(l17, l16) != 0 {
                                                                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l3, l0, ops::i32_add(l13, 1i32), ops::i32_add(l17, 1i32), host)?;
                                                                                            l11 = 1114375i32;
                                                                                            l12 = 1i32;
                                                                                            l13 = ops::i32_add(l17, 1i32);
                                                                                        } else {
                                                                                            l11 = l14;
                                                                                            l12 = 1i32;
                                                                                            l13 = ops::i32_add(l13, 1i32);
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    l11 = l14;
                                                                                    l12 = 1i32;
                                                                                    l13 = ops::i32_add(l13, 1i32);
                                                                                }
                                                                            }
                                                                        } else {
                                                                            l11 = l14;
                                                                            l12 = 1i32;
                                                                            l13 = ops::i32_add(l13, 1i32);
                                                                        }
                                                                    }
                                                                } else {
                                                                    l11 = l14;
                                                                    l12 = 1i32;
                                                                    l13 = ops::i32_add(l13, 1i32);
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l13, host)?;
                                                            'blk_28: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                                    s_i32_0 = dispatch.call_p_i64_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i64_0, l1, l12, l11, host)?;
                                                                    l21 = s_i32_0;
                                                                    'blk_29: {
                                                                        if ops::i32_eq(l21, 2i32) != 0 {
                                                                            return Ok(2i32);
                                                                        }
                                                                    }
                                                                    'blk_30: {
                                                                        if ops::i32_eq(l21, 1i32) != 0 {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                                            l11 = -1i32;
                                                                            l12 = 1i32;
                                                                            l13 = ops::i32_add(l13, 1i32);
                                                                        } else {
                                                                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                                                            l11 = l14;
                                                                            l12 = 1i32;
                                                                            l13 = ops::i32_add(l13, 1i32);
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l0, l13, host)?;
                                                                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l13, host)?;
                                                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 6usize, l3, s_i64_1, s_i64_2, host)?;
                                                                    l11 = l14;
                                                                    l12 = 1i32;
                                                                    l13 = ops::i32_add(l13, 1i32);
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
            continue 'blk_3;
            break 'blk_3;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_b511e3779b36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_ne(l1, 1i32) != 0 {
            return Ok(l1);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l3, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_8390b4b75b80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l6 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l1, l3, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l4, host)?;
            l5 = s_i32_0;
            'blk_4: {
                if ops::i32_lt_s(l5, 0i32) != 0 {
                    return Ok(0i32);
                }
            }
            'blk_5: {
                if l5 != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l6, l4, host)?;
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_6c67ad570adb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4i32, host)?;
    l7 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l7, l0, host)?;
    'blk_1: {
        if l1 != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 2usize, l7, l2, l3, host)?;
        }
    }
    'blk_2: {
        if l4 != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 2usize, l7, l5, l6, host)?;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
    l8 = s_i32_0;
    'blk_3: {
        if ops::i32_eqz(l8) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 40i32, host)?;
    l13 = s_i32_0;
    l10 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, l10, host)?;
            l11 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 0u32)?;
            l12 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l13, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l13, 8u32)?;
                    s_i64_3 = ops::i64_load(vm, 0, l13, 16u32)?;
                    s_i32_2 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 9usize, s_i64_2, s_i64_3, l2, l3, host)?;
                    s_i64_3 = ops::i64_load(vm, 0, l13, 24u32)?;
                    s_i64_4 = ops::i64_load(vm, 0, l13, 32u32)?;
                    s_i32_3 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 9usize, s_i64_3, s_i64_4, l5, l6, host)?;
                    'blk_7: {
                        if ops::i32_and(ops::i32_eq(s_i32_0, l0), ops::i32_and(ops::i32_or(ops::i32_eqz(l1), s_i32_2), ops::i32_or(ops::i32_eqz(l4), s_i32_3))) != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l12, host)?;
                            l14 = s_i32_0;
                            'blk_8: {
                                if ops::i32_lt_s(l14, 0i32) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            'blk_9: {
                                if l14 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 40i32, host)?;
                                    l15 = s_i32_0;
                                    ops::i64_store(vm, 0, l15, 0u32, l12)?;
                                    s_i64_1 = ops::i64_load(vm, 0, l13, 8u32)?;
                                    ops::i64_store(vm, 0, l15, 8u32, s_i64_1)?;
                                    s_i64_1 = ops::i64_load(vm, 0, l13, 16u32)?;
                                    ops::i64_store(vm, 0, l15, 16u32, s_i64_1)?;
                                    s_i64_1 = ops::i64_load(vm, 0, l13, 24u32)?;
                                    ops::i64_store(vm, 0, l15, 24u32, s_i64_1)?;
                                    s_i64_1 = ops::i64_load(vm, 0, l13, 32u32)?;
                                    ops::i64_store(vm, 0, l15, 32u32, s_i64_1)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l16, l15, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_f401a8b366e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 0usize, 1114696i32, 1i32, l0, l1, 1i32, ops::i64_extend_i32_u(l2), 0i64, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l13 = s_i32_0;
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l5, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l6, 0u32)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 0usize, 1114722i32, 1i32, l7, 0i64, 0i32, 0i64, 0i64, host)?;
            l8 = s_i32_0;
            'blk_4: {
                if ops::i32_eqz(l8) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l8, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l10, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l12 = s_i32_0;
                    ops::i64_store(vm, 0, l12, 0u32, l7)?;
                    s_i64_1 = ops::i64_load(vm, 0, l11, 24u32)?;
                    ops::i64_store(vm, 0, l12, 8u32, s_i64_1)?;
                    s_i64_1 = ops::i64_load(vm, 0, l11, 32u32)?;
                    ops::i64_store(vm, 0, l12, 16u32, s_i64_1)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l13, l12, host)?;
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_239857a26fba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 0usize, 1114758i32, 1i32, l0, 0i64, 0i32, 0i64, 0i64, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(-1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    return Ok(ops::i32_gt_u(s_i32_0, 0i32));
    }

    #[inline(never)]
    pub fn f_a0a8a6920e04(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, s_i32_1, host)?;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eqz(l5) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                    return Ok(s_i32_0);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l3, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_shl(ops::i32_mul(l6, l5), 2i32), host)?;
            l9 = s_i32_0;
            l7 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l7, host)?;
                    l10 = s_i32_0;
                    l8 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l8, l5) != 0 {
                                break 'blk_6;
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(s_i32_0, 1i32), host)?;
                            l11 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l10, host)?;
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 7usize, l4, l8, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 8usize, l4, l8, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l11, s_i64_1, s_i64_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l9, l11, host)?;
                            l8 = ops::i32_add(l8, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l3 = l9;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_247d0763535e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l10, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l9, 2i32), host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l9) != 0 {
                        break 'blk_4;
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(s_i32_1, l8), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, s_i32_1, host)?;
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
            l10 = s_i32_0;
            'blk_6: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l10, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, 3i32) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l11, host)?;
            l16 = s_i32_0;
            l15 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l16) != 0 {
                        break 'blk_9;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i32_1, 1i32, l14, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
                    l10 = s_i32_0;
                    'blk_11: {
                        if ops::i32_eqz(l10) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
                    l19 = s_i32_0;
                    l18 = 0i32;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l18, l19) != 0 {
                                break 'blk_12;
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                            l18 = ops::i32_add(l18, 1i32);
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l12, host)?;
            l16 = s_i32_0;
            l15 = 0i32;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l16) != 0 {
                        break 'blk_14;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, s_i32_1, 2i32, l14, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
                    l10 = s_i32_0;
                    'blk_16: {
                        if ops::i32_eqz(l10) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
                    l19 = s_i32_0;
                    l18 = 0i32;
                    'blk_17: {
                        'blk_18: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l18, l19) != 0 {
                                break 'blk_17;
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                            l18 = ops::i32_add(l18, 1i32);
                            continue 'blk_18;
                            break 'blk_18;
                        }
                    }
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, 0i32, 0i32, l14, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
            l10 = s_i32_0;
            'blk_19: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
            l19 = s_i32_0;
            l18 = 0i32;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l19) != 0 {
                        break 'blk_20;
                    }
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_9310fb8755d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, 3i32) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i32_eqz(l2) != 0 {
                    s_i32_0 = 1114723i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l2, 1i32) != 0 {
                            s_i32_0 = 1114683i32;
                        } else {
                            s_i32_0 = 1114726i32;
                        }
                    }
                }
            }
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 0usize, l0, l1, l3, host)?;
            l4 = s_i32_0;
            'blk_5: {
                if ops::i32_eqz(l4) != 0 {
                    return Ok(2i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 0u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
                    l8 = s_i32_0;
                    'blk_8: {
                        if ops::i32_lt_s(l8, 0i32) != 0 {
                            return Ok(2i32);
                        }
                    }
                    'blk_9: {
                        if ops::i32_eqz(l8) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                            l9 = s_i64_0;
                            s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
                            l10 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l9, host)?;
                                    l11 = s_i32_0;
                                    'blk_11: {
                                        if ops::i32_eq(l11, 2i32) != 0 {
                                            return Ok(2i32);
                                        }
                                    }
                                    'blk_12: {
                                        if ops::i32_eq(l11, 1i32) != 0 {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                            l12 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                                            'blk_13: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                    l13 = s_i32_0;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l13, l9, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l13, host)?;
                                                    l11 = s_i32_0;
                                                    'blk_14: {
                                                        if ops::i32_eq(l11, 2i32) != 0 {
                                                            return Ok(2i32);
                                                        }
                                                    }
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_and(ops::i32_eq(l11, 1i32), s_i32_1) != 0 {
                                                            return Ok(1i32);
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
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l0, host)?;
            l11 = s_i32_0;
            'blk_17: {
                if ops::i32_eq(l11, 2i32) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_18: {
                if ops::i32_eq(l11, 1i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l13 = s_i32_0;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l13, l0, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l13, host)?;
                            l11 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l11, 2i32) != 0 {
                                    return Ok(2i32);
                                }
                            }
                            'blk_21: {
                                if ops::i32_eq(l11, 1i32) != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    l14 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, 0i32, host)?;
                                    'blk_22: {
                                        if ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), ops::i32_eq(s_i32_1, 1116352i32)) != 0 {
                                            return Ok(1i32);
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
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_d0e2e5561c0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, 0i32, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_and(s_i32_0, ops::i32_eq(s_i32_1, 1114376i32)) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l1 = s_i32_0;
        } else {
            l1 = l0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_add(l2, 4i32), host)?;
    l4 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 3usize, l1, l3, host)?;
            l5 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 4usize, l1, l3, host)?;
            'blk_4: {
                if ops::i32_and(ops::i64_eqz(s_i64_0), ops::i32_and(ops::i64_gt_u(l5, 0i64), ops::i64_lt_u(l5, 128i64))) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, ops::i32_wrap_i64(l5), host)?;
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_aa48945b352a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 0usize, 1114722i32, 1i32, l0, 0i64, 0i32, 0i64, 0i64, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l3, host)?;
            l4 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l4, 24u32)?;
            l5 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l4, 32u32)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l5, host)?;
                    l7 = s_i32_0;
                    'blk_5: {
                        if ops::i32_eq(l7, 2i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    'blk_6: {
                        if ops::i32_eq(l7, 1i32) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l8 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    return Ok(l8);
                                }
                            }
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_b161fbe097e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 0usize, l0, l1, 1114686i32, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
            l6 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 16u32)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l6, host)?;
                    l8 = s_i32_0;
                    'blk_5: {
                        if ops::i32_eq(l8, 2i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    'blk_6: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    return Ok(l9);
                                }
                            }
                        }
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_10bc49daf697(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l4, l3) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1116304i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, 1116304i32, 1116305i32, host)?;
    l5 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_sub(l5, 1i32), host)?;
    'blk_3: {
        if ops::i32_or(ops::i32_gt_u(l5, l3), ops::i32_ne(s_i32_1, 1116305i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l0, l4, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l4, 1i32), host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l9 = s_i32_0;
    'blk_4: {
        if ops::i32_ge_u(l7, l5) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
            l7 = ops::i32_add(l7, 1i32);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            'blk_6: {
                if ops::i32_ne(s_i32_0, 1116306i32) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, ops::i32_add(l7, 1i32), host)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l9, host)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l7 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l10 = s_i32_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
            l7 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            if ops::i32_or(ops::i32_ge_u(l7, l5), ops::i32_ne(s_i32_1, 1116307i32)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, ops::i32_add(l7, 1i32), host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
            l7 = s_i32_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l5) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    l11 = s_i32_0;
                    'blk_13: {
                        if ops::i32_eq(l11, 1116308i32) != 0 {
                            l7 = ops::i32_add(l7, 1i32);
                            break 'blk_11;
                        }
                    }
                    'blk_14: {
                        if ops::i32_ne(l11, 1116309i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    if ops::i32_ge_u(l7, l5) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    'blk_15: {
                        if ops::i32_eq(s_i32_0, 1114382i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l0, l7, host)?;
                            'blk_16: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l7 = s_i32_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l0, l7, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l7 = s_i32_0;
                        }
                    }
                    'blk_18: {
                        if ops::i32_lt_u(l7, l5) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                            'blk_19: {
                                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                                    l7 = ops::i32_add(l7, 1i32);
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l0, l7, host)?;
                                    'blk_20: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Ok(0i32);
                                        }
                                    }
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l7 = s_i32_0;
                                }
                            }
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l12 = ops::i32_sub(l5, 1i32);
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, l7, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_21: {
        if s_i32_0 != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, ops::i32_add(l4, 1i32), l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l7, l12, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, 56i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, l2)?;
    ops::i32_store(vm, 0, l16, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 8u32, l15)?;
    ops::i32_store(vm, 0, l16, 12u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 16u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 20u32, l8)?;
    ops::i32_store(vm, 0, l16, 24u32, l9)?;
    ops::i32_store(vm, 0, l16, 28u32, l10)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 4i32, host)?;
    ops::i32_store(vm, 0, l16, 32u32, s_i32_1)?;
    ops::i32_store(vm, 0, l16, 36u32, l13)?;
    ops::i32_store(vm, 0, l16, 40u32, l14)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
    ops::i32_store(vm, 0, l16, 44u32, s_i32_1)?;
    ops::i32_store(vm, 0, l16, 48u32, l6)?;
    vm.set_mapped_i32(g_map, 2usize, l5)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_c6a173a1d1ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i32_0;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, 1i32, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eqz(l5) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l5, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_ec9ba05939aa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 0i32, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l2, l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_or(ops::i32_eq(l3, 1116311i32), ops::i32_eq(l3, 1116312i32)) != 0 {
            l4 = ops::i32_eq(l3, 1116312i32);
            l6 = ops::i32_add(l2, 1i32);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, host)?;
            l6 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            'blk_4: {
                if ops::i32_or(ops::i32_ge_u(l6, l1), ops::i32_ne(s_i32_1, 1114382i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            vm.set_mapped_i32(g_map, 1usize, 1i32)?;
            return Ok(1i32);
        }
    }
    'blk_6: {
        if ops::i32_or(ops::i32_or(ops::i32_eq(l3, 1116315i32), ops::i32_eq(l3, 1116329i32)), ops::i32_or(ops::i32_eq(l3, 1116335i32), ops::i32_or(ops::i32_eq(l3, 1116336i32), ops::i32_eq(l3, 1116342i32)))) != 0 {
            l6 = ops::i32_add(l2, 1i32);
            l4 = 0i32;
            'blk_7: {
                if ops::i32_lt_u(l6, l1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1114629i32) != 0 {
                            l4 = 1i32;
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                }
            }
            'blk_9: {
                if ops::i32_eq(l3, 1116335i32) != 0 {
                    l6 = ops::i32_add(l6, 1i32);
                }
            }
            'blk_10: {
                if ops::i32_eq(l3, 1116315i32) != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l5 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            vm.set_mapped_i32(g_map, 1usize, l5)?;
            return Ok(1i32);
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_5b6f12a91d13(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l4) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 0i32, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l5, 1116333i32) != 0 {
            return Ok(l16);
        }
    }
    'blk_3: {
        if ops::i32_eq(l5, 1116304i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l3, 0i32, 0i32, host)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_eqz(l6) != 0 {
                    return Ok(l16);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 1i32, host)?;
            l7 = s_i32_0;
            'blk_5: {
                if ops::i32_lt_u(l7, l4) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l7, host)?;
                    'blk_6: {
                        if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                            l7 = ops::i32_add(l7, 1i32);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l7, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, 1116306i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, ops::i32_add(l7, 1i32), host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                            l7 = s_i32_0;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l8 = l7;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l7, host)?;
                    l7 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l7, host)?;
                    if ops::i32_or(ops::i32_ge_u(l7, l4), ops::i32_ne(s_i32_1, 1116307i32)) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, l7, 1116307i32, 1116308i32, host)?;
                    l7 = s_i32_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l3, l8, l7, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l3, l7, ops::i32_sub(l4, 1i32), host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 48i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l0)?;
            ops::i64_store(vm, 0, l15, 8u32, l1)?;
            ops::i32_store(vm, 0, l15, 16u32, 1i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 8u32)?;
            ops::i32_store(vm, 0, l15, 20u32, s_i32_1)?;
            ops::i32_store(vm, 0, l15, 24u32, 2i32)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 28u32)?;
            ops::i32_store(vm, 0, l15, 28u32, s_i32_1)?;
            ops::i32_store(vm, 0, l15, 32u32, l9)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 36u32)?;
            ops::i32_store(vm, 0, l15, 36u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 40u32)?;
            ops::i32_store(vm, 0, l15, 40u32, s_i32_1)?;
            ops::i32_store(vm, 0, l15, 44u32, l10)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l16, l15, host)?;
            return Ok(l16);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l11 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l3, 0i32, l4, host)?;
    l13 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_12: {
        if s_i32_0 != 0 {
            return Ok(l16);
        }
    }
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 14usize, l13, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 48i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l0)?;
    ops::i64_store(vm, 0, l15, 8u32, l1)?;
    ops::i32_store(vm, 0, l15, 16u32, l11)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l14, 0i32, s_i32_3, host)?;
    ops::i32_store(vm, 0, l15, 20u32, s_i32_1)?;
    ops::i32_store(vm, 0, l15, 24u32, l12)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    ops::i32_store(vm, 0, l15, 28u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, 4i32, host)?;
    ops::i32_store(vm, 0, l15, 32u32, s_i32_1)?;
    ops::i32_store(vm, 0, l15, 36u32, l13)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l14, 0i32, s_i32_3, host)?;
    ops::i32_store(vm, 0, l15, 40u32, s_i32_1)?;
    ops::i32_store(vm, 0, l15, 44u32, l14)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l16, l15, host)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_4e5230db4983(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_le_u(l1, 1i32) != 0 {
            return Ok(l0);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, ops::i32_shl(l1, 2i32), host)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, s_i32_2, host)?;
    l3 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l1) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l3, host)?;
            l6 = s_i32_0;
            l4 = l3;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l4) != 0 {
                        break 'blk_4;
                    }
                    l5 = ops::i32_sub(l4, 1i32);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l6, 24u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 24u32)?;
                    s_i32_0 = ops::i32_lt_u(s_i32_0, s_i32_1);
                    s_i32_1 = ops::i32_load(vm, 0, l6, 24u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l7, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l6, 0u32)?;
                    s_i64_3 = ops::i64_load(vm, 0, l6, 8u32)?;
                    s_i64_4 = ops::i64_load(vm, 0, l7, 0u32)?;
                    s_i64_5 = ops::i64_load(vm, 0, l7, 8u32)?;
                    s_i32_1 = ops::i32_eq(s_i32_1, s_i32_2);
                    s_i32_2 = dispatch.call_p_i64_i64_i64_i64_ret_i32(vm, c_map, 4usize, s_i64_2, s_i64_3, s_i64_4, s_i64_5, host)?;
                    l8 = ops::i32_or(s_i32_0, ops::i32_and(s_i32_1, s_i32_2));
                    if ops::i32_eqz(l8) != 0 {
                        break 'blk_4;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l2, l4, l7, host)?;
                    l4 = l5;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l2, l4, l6, host)?;
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_2d3e09934130(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(l37);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l23 = s_i32_0;
    l4 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_3;
            }
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l2, l4, host)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 6usize, 1114758i32, 0i32, 0i64, 0i64, 1i32, l5, 0i64, host)?;
            l6 = s_i32_0;
            'blk_5: {
                if ops::i32_eqz(l6) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l6, l8, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                    l10 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
                    l11 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l10, l11, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l10, host)?;
                            l12 = s_i32_0;
                            'blk_9: {
                                if ops::i32_eq(l12, 2i32) != 0 {
                                    return Ok(0i32);
                                }
                            }
                            'blk_10: {
                                if ops::i32_eq(l12, 1i32) != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l13 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l13, 0i32, host)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l13, 2i32, host)?;
                                    'blk_11: {
                                        if ops::i32_and(ops::i32_eq(s_i32_0, 3i32), ops::i32_and(ops::i32_eq(s_i32_1, 1114696i32), ops::i32_eq(s_i32_2, 1114686i32))) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l13, 1i32, host)?;
                                            l14 = s_i64_0;
                                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l13, 1i32, host)?;
                                            l15 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l14, l15, host)?;
                                            l12 = s_i32_0;
                                            'blk_12: {
                                                if ops::i32_eq(l12, 2i32) != 0 {
                                                    return Ok(0i32);
                                                }
                                            }
                                            'blk_13: {
                                                if ops::i32_eq(l12, 1i32) != 0 {
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l16 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l16, host)?;
                                                    l17 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l17, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l17, 0i32, host)?;
                                                    'blk_14: {
                                                        if ops::i32_and(ops::i32_gt_u(s_i32_0, 0i32), ops::i32_eq(s_i32_1, 1116352i32)) != 0 {
                                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l10, host)?;
                                                            l18 = s_i32_0;
                                                            'blk_15: {
                                                                if ops::i32_eqz(l18) != 0 {
                                                                    return Ok(0i32);
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i64_i64_i32_i32_i32_ret_i32(vm, c_map, 16usize, l14, l15, 1i32, l18, l16, host)?;
                                                            l16 = s_i32_0;
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 17usize, l14, l15, l16, host)?;
                                                    l19 = s_i32_0;
                                                    'blk_16: {
                                                        if l19 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                                                            l20 = s_i32_0;
                                                            l21 = 0i32;
                                                            'blk_17: {
                                                                'blk_18: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_ge_u(l21, l20) != 0 {
                                                                        break 'blk_17;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l21, host)?;
                                                                    l22 = s_i32_0;
                                                                    s_i64_1 = ops::i64_load(vm, 0, l22, 0u32)?;
                                                                    s_i64_2 = ops::i64_load(vm, 0, l22, 8u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l23, s_i64_1, s_i64_2, host)?;
                                                                    'blk_19: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            s_i64_1 = ops::i64_load(vm, 0, l22, 0u32)?;
                                                                            s_i64_2 = ops::i64_load(vm, 0, l22, 8u32)?;
                                                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 19usize, l23, s_i64_1, s_i64_2, host)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l24, l22, host)?;
                                                                        }
                                                                    }
                                                                    l21 = ops::i32_add(l21, 1i32);
                                                                    continue 'blk_18;
                                                                    break 'blk_18;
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
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l24, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
    l26 = s_i32_0;
    'blk_20: {
        if ops::i32_gt_u(l26, 0i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, 16i32, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, 16i32, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, 32i32, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            l32 = 0i32;
            l27 = 0i32;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l27, l26) != 0 {
                        break 'blk_21;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, l27, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 28u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l33, host)?;
                    l34 = s_i32_0;
                    l35 = 0i32;
                    'blk_23: {
                        'blk_24: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l35, l34) != 0 {
                                break 'blk_23;
                            }
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, l35, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l31, s_i32_1, host)?;
                            l35 = ops::i32_add(l35, 1i32);
                            continue 'blk_24;
                            break 'blk_24;
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l22, 32u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l28, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l22, 36u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l29, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l22, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l30, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 20u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l32 = 1i32;
                        }
                    }
                    l27 = ops::i32_add(l27, 1i32);
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, 56i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 8u32, l32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 16u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 20u32, l1)?;
            ops::i32_store(vm, 0, l36, 24u32, l0)?;
            ops::i32_store(vm, 0, l36, 28u32, l31)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l28, l1, host)?;
            ops::i32_store(vm, 0, l36, 32u32, s_i32_1)?;
            ops::i32_store(vm, 0, l36, 36u32, l29)?;
            ops::i32_store(vm, 0, l36, 40u32, l30)?;
            ops::i32_store(vm, 0, l36, 44u32, l25)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, 4i32, host)?;
            ops::i32_store(vm, 0, l36, 48u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l37, l36, host)?;
        }
    }
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_b449eb43339b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_i64_i32_ret_i32(vm, c_map, 0usize, l0, l1, 1114686i32, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(2i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_2 = ops::i64_load(vm, 0, l5, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_i64_i64_ret_i32(vm, c_map, 3usize, 1114758i32, 1i32, s_i64_2, 0i64, 0i32, 0i64, 0i64, host)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_eqz(l6) != 0 {
                    return Ok(2i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l8, host)?;
                    l9 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 24u32)?;
                    l10 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 32u32)?;
                    l11 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l10, host)?;
                            l12 = s_i32_0;
                            'blk_8: {
                                if ops::i32_eq(l12, 2i32) != 0 {
                                    return Ok(2i32);
                                }
                            }
                            'blk_9: {
                                if ops::i32_eq(l12, 1i32) != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l13 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, 0i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                                            'blk_11: {
                                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                                    return Ok(1i32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

}
