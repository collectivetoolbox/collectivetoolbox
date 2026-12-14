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

//! Generated native Rust WebAssembly substitute chunk `85900_45992`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_3f920f0e5fe8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
        if ops::i32_eqz(l0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    l3 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l1, l3), 0u32)?;
            l4 = s_i32_0;
            l5 = ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 65i32), ops::i32_le_u(l4, 90i32)), ops::i32_or(ops::i32_and(ops::i32_ge_u(l4, 97i32), ops::i32_le_u(l4, 122i32)), ops::i32_eq(l4, 95i32)));
            l6 = ops::i32_and(ops::i32_ge_u(l4, 48i32), ops::i32_le_u(l4, 57i32));
            'blk_5: {
                if ops::i32_eqz(l3) != 0 {
                    'blk_6: {
                        if ops::i32_eqz(l5) != 0 {
                            return Ok(0i32);
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eqz(ops::i32_or(l5, l6)) != 0 {
                            return Ok(0i32);
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_dc162e1b5ee5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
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
            l8 = 0i64;
            'blk_6: {
                if l1 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
                    'blk_7: {
                        if ops::i32_lt_u(l5, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l1, l5, host)?;
                            l8 = s_i64_0;
                        }
                    }
                }
            }
            'blk_8: {
                if ops::i32_and(ops::i32_eq(l2, 1i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                } else {
                    'blk_9: {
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
    pub fn f_3356a557a5ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4096i32, host)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4096i32, host)?;
    vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4096i32, host)?;
    vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 3usize, 0i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4096i32, host)?;
    vm.set_mapped_i32(g_map, 4usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 4096i32, host)?;
    vm.set_mapped_i32(g_map, 5usize, s_i32_0)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_bd7680981515(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l2 = ops::i32_add(l0, ops::i32_shl(ops::i32_and(l1, 1023i32), 2i32));
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l3) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, l3)?;
        }
    }
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_382e2d48dc77(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = ops::i32_add(s_i32_0, ops::i32_shl(ops::i32_and(ops::i32_wrap_i64(l0), 1023i32), 2i32));
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 0u32)?;
            'blk_4: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
                    vm.set_mapped_i32(g_map, 1usize, s_i32_0)?;
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    return Ok(s_i32_0);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_ad8e3cfc6c8e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, ops::i32_wrap_i64(l0), host)?;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l5, host)?;
            l6 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    return Ok(());
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l0)?;
    ops::i32_store(vm, 0, l6, 8u32, l1)?;
    ops::i32_store(vm, 0, l6, 12u32, l2)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l6, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_1b0e1d58f712(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l3 = ops::i32_and(l2, 1023i32);
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_1, l1, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1, host)?;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l9, l10, host)?;
    l11 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l11) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 12usize, 12i32, 4909054854244099169i64, 1179935556i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l11, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 0i32, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l11, 0i32, host)?;
    'blk_6: {
        if ops::i32_and(ops::i32_eq(s_i32_0, 1i32), ops::i32_or(ops::i32_eq(s_i32_1, 1116067i32), ops::i32_eq(s_i32_2, 1114726i32))) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 12usize, 14i32, 2337475284979638610i64, 110386723317092i64, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l2)?;
    ops::i32_store(vm, 0, l7, 4u32, l1)?;
    ops::i32_store(vm, 0, l7, 8u32, l11)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l4, l7, host)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_8a7a00934276(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 1i32) != 0 {
            return Ok(1i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 2i32) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, 1116073i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, 1114729i32, host)?;
    dispatch.call_p_i32_i64_i64_i32_ret_void(vm, c_map, 3usize, l2, l0, 0i64, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, 1114712i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, 1114730i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l3 = s_i32_0;
    'blk_3: {
        if ops::i32_eqz(l3) != 0 {
            return Ok(2i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, 0i32, host)?;
    'blk_4: {
        if ops::i32_and(ops::i32_eq(s_i32_0, 1i32), ops::i32_eq(s_i32_1, 1114428i32)) != 0 {
            dispatch.call_p_i64_i32_i32_ret_void(vm, c_map, 7usize, l0, 2i32, 0i32, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l3, 0i32, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 7306087014282322242i64, 1953066016i64, host)?;
            return Ok(2i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    'blk_6: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 1114376i32), ops::i32_ne(s_i32_1, s_i32_2)) != 0 {
            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, 12i32, 7306087014282322242i64, 1953066016i64, host)?;
            return Ok(2i32);
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i64_i32_i32_ret_void(vm, c_map, 7usize, l0, 1i32, s_i32_2, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_4352f3ea4ace(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i64_i32_i32_ret_void(vm, c_map, 13usize, l12, 1i32, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l1, l13, host)?;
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
    pub fn f_4f9af912dedf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = ops::i32_add(s_i32_0, ops::i32_shl(ops::i32_and(ops::i32_wrap_i64(l0), 1023i32), 2i32));
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 0u32)?;
            'blk_4: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    return Ok(s_i32_0);
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_8a2ee3953f4d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, ops::i32_wrap_i64(l0), host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l4, host)?;
            l5 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l5, 0u32)?;
            'blk_3: {
                if ops::i64_eq(s_i64_0, l0) != 0 {
                    ops::i32_store(vm, 0, l5, 8u32, l1)?;
                    return Ok(());
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l0)?;
    ops::i32_store(vm, 0, l5, 8u32, l1)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l5, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_452dfe196243(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 40i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 2i32, host)?;
    l0 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1114703i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l1 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l3, host)?;
            l4 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l4, 0u32)?;
            l5 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l7, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l7, 32u32)?;
                    'blk_6: {
                        if ops::i32_and(ops::i32_eq(s_i32_0, 1114703i32), ops::i64_eqz(s_i64_1)) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l7, 24u32)?;
                            l6 = s_i64_0;
                            'blk_7: {
                                if ops::i64_ne(l5, l6) != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i32_wrap_i64(l6), host)?;
                                    l9 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
                                    l8 = s_i32_0;
                                    ops::i64_store(vm, 0, l8, 0u32, l6)?;
                                    ops::i64_store(vm, 0, l8, 8u32, l5)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, l8, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 2i32, host)?;
    l0 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1114704i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l1 = s_i32_0;
    'blk_8: {
        if ops::i32_eqz(l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l3, l2) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l3, host)?;
            l4 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l4, 0u32)?;
            l5 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l7, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    s_i64_1 = ops::i64_load(vm, 0, l7, 16u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l7, 8u32)?;
                    s_i32_1 = ops::i32_and(ops::i64_eqz(s_i64_1), ops::i64_eq(s_i64_2, 1114727i64));
                    s_i64_2 = ops::i64_load(vm, 0, l7, 32u32)?;
                    'blk_12: {
                        if ops::i32_and(ops::i32_eq(s_i32_0, 1114704i32), ops::i32_and(s_i32_1, ops::i64_eqz(s_i64_2))) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l7, 24u32)?;
                            l6 = s_i64_0;
                            'blk_13: {
                                if ops::i64_ne(l5, l6) != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i32_wrap_i64(l6), host)?;
                                    l9 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
                                    l8 = s_i32_0;
                                    ops::i64_store(vm, 0, l8, 0u32, l6)?;
                                    ops::i64_store(vm, 0, l8, 8u32, l5)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, l8, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l3 = ops::i32_add(l3, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_60e4c6292350(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(-1i32);
        }
    }
    dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 3i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l0, host)?;
    l2 = s_i32_0;
    'blk_4: {
        if ops::i32_eq(l2, 2i32) != 0 {
            return Ok(-1i32);
        }
    }
    'blk_5: {
        if ops::i32_eqz(l2) != 0 {
            dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 2i32, host)?;
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
    l9 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(ops::i32_and(ops::i32_wrap_i64(l0), 1023i32), 2i32)), 0u32)?;
    l4 = s_i32_0;
    'blk_6: {
        if l4 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 0u32)?;
                    'blk_9: {
                        if ops::i64_eq(s_i64_0, l0) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                            l8 = s_i64_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_60e4c6292350(vm, dispatch, g_map, c_map, l8, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l10 = s_i32_0;
                            'blk_10: {
                                if ops::i32_lt_s(l10, 0i32) != 0 {
                                    return Ok(-1i32);
                                }
                            }
                            'blk_11: {
                                if l10 != 0 {
                                    dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 2i32, host)?;
                                    return Ok(0i32);
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(s_i32_0, ops::i32_shl(ops::i32_and(ops::i32_wrap_i64(l0), 1023i32), 2i32)), 0u32)?;
    l4 = s_i32_0;
    'blk_12: {
        if l4 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l7, 0u32)?;
                    'blk_15: {
                        if ops::i64_eq(s_i64_0, l0) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                            l8 = s_i64_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_60e4c6292350(vm, dispatch, g_map, c_map, l8, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l10 = s_i32_0;
                            'blk_16: {
                                if ops::i32_lt_s(l10, 0i32) != 0 {
                                    return Ok(-1i32);
                                }
                            }
                            'blk_17: {
                                if l10 != 0 {
                                    dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 2i32, host)?;
                                    return Ok(0i32);
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l9, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l11 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
            l12 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
            l13 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 24u32)?;
            l14 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 32u32)?;
            l15 = s_i64_0;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l12, l13, host)?;
            'blk_19: {
                if ops::i32_and(ops::i32_eq(l11, 1114722i32), s_i32_1) != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_60e4c6292350(vm, dispatch, g_map, c_map, l12, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l10 = s_i32_0;
                    'blk_20: {
                        if ops::i32_lt_s(l10, 0i32) != 0 {
                            return Ok(-1i32);
                        }
                    }
                    'blk_21: {
                        if ops::i32_eqz(l10) != 0 {
                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 2i32, host)?;
                            return Ok(0i32);
                        }
                    }
                } else {
                    s_i32_2 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l12, l13, host)?;
                    'blk_22: {
                        if ops::i32_and(ops::i32_eq(l11, 1114696i32), ops::i32_and(ops::i32_and(ops::i64_eqz(l15), ops::i64_eq(l14, 1114682i64)), s_i32_2)) != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l12, host)?;
                            l2 = s_i32_0;
                            'blk_23: {
                                if ops::i32_eq(l2, 2i32) != 0 {
                                    return Ok(-1i32);
                                }
                            }
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                            'blk_24: {
                                if ops::i32_and(ops::i32_eq(l2, 1i32), s_i32_1) != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_60e4c6292350(vm, dispatch, g_map, c_map, l12, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l10 = s_i32_0;
                                    'blk_25: {
                                        if ops::i32_lt_s(l10, 0i32) != 0 {
                                            return Ok(-1i32);
                                        }
                                    }
                                    'blk_26: {
                                        if ops::i32_eqz(l10) != 0 {
                                            dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 2i32, host)?;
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
    dispatch.call_p_i64_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
    return Ok(1i32);
    }

}
