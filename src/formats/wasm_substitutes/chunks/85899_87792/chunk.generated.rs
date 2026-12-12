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

//! Generated native Rust WebAssembly substitute chunk `85899_87792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_40357722214e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, l1, l2, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_83d5ea6a9bd3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l3, 0u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_5b69924e2be0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                    l9 = 0i32;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l9, l0) != 0 {
                                break 'blk_5;
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l8, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, s_i32_2, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                                    'blk_8: {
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
                                    'blk_9: {
                                        if ops::i32_ge_s(l3, 0i32) != 0 {
                                            return Ok(l3);
                                        }
                                    }
                                }
                            }
                            l9 = ops::i32_add(l9, 1i32);
                            continue 'blk_6;
                            break 'blk_6;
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
    pub fn f_df482d2d4cc0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                    l9 = 0i32;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l9, l0) != 0 {
                                break 'blk_5;
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l8, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, s_i32_2, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l9, 1i32, l1, l2, host)?;
                                    l3 = s_i32_0;
                                    'blk_8: {
                                        if ops::i32_ge_s(l3, 0i32) != 0 {
                                            return Ok(l3);
                                        }
                                    }
                                }
                            }
                            l9 = ops::i32_add(l9, 1i32);
                            continue 'blk_6;
                            break 'blk_6;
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
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l0) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l9, 1i32, l1, l2, host)?;
            l3 = s_i32_0;
            'blk_11: {
                if ops::i32_ge_s(l3, 0i32) != 0 {
                    return Ok(l3);
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    return Ok(-1i32);
    }

    #[inline(never)]
    pub fn f_d45de3f711c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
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
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l15, host)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l17, host)?;
                    l18 = s_i32_0;
                    l43 = 0i32;
                    l19 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l19, l1) != 0 {
                                break 'blk_6;
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l18, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l18, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l19, s_i32_1, s_i32_2, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, l18, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            l43 = 1i32;
                                            break 'blk_6;
                                        }
                                    }
                                }
                            }
                            l19 = ops::i32_add(l19, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    'blk_10: {
                        if ops::i32_eqz(l43) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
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
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_11;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
            l8 = s_i32_0;
            l7 = ops::i32_add(l6, 1i32);
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l5) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 0u32)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l9, 4u32)?;
                    s_i32_1 = ops::i32_and(s_i32_1, s_i32_2);
                    s_i32_2 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l9, 0u32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_2, s_i32_3, host)?;
                    'blk_15: {
                        if ops::i32_or(s_i32_0, ops::i32_and(s_i32_1, s_i32_2)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 20u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l9, 16u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l9, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_shl(l11, 2i32), host)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_17: {
                'blk_18: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l11) != 0 {
                        break 'blk_17;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l13, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    l14 = s_i32_0;
                    'blk_19: {
                        if ops::i32_or(ops::i32_eq(l14, 0i32), ops::i32_eq(l14, 1i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 2i32)), 0u32, l14)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_18;
                    break 'blk_18;
                }
            }
            ops::i32_store(vm, 0, l8, 28u32, l12)?;
            ops::i32_store(vm, 0, l8, 32u32, l11)?;
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l6 = 0i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_20;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 9usize, s_i32_0, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 32u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_22: {
                'blk_23: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l11) != 0 {
                        break 'blk_22;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 2i32)), 0u32)?;
                    l14 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
                    'blk_24: {
                        if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_23;
                    break 'blk_23;
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    l28 = 0i32;
    l1 = 0i32;
    'blk_25: {
        'blk_26: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, l0) != 0 {
                break 'blk_25;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 16u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l20, host)?;
            l21 = s_i32_0;
            l22 = 0i32;
            'blk_27: {
                'blk_28: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l22, l21) != 0 {
                        break 'blk_27;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l22, host)?;
                    l24 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_1, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l26, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l26, host)?;
                    'blk_29: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l26, host)?;
                    l27 = s_i32_0;
                    'blk_30: {
                        if ops::i32_eqz(l27) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    ops::i32_store(vm, 0, l24, 28u32, l26)?;
                    l23 = 0i32;
                    'blk_31: {
                        'blk_32: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l23, l22) != 0 {
                                break 'blk_31;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l23, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 28u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l24, 16u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l24, 20u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l25, 16u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l25, 20u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                            'blk_33: {
                                if ops::i32_and(ops::i32_eq(s_i32_0, l26), s_i32_1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l23 = ops::i32_add(l23, 1i32);
                            continue 'blk_32;
                            break 'blk_32;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, 99i32, l28, host)?;
                    l29 = s_i32_0;
                    l28 = ops::i32_add(l28, 1i32);
                    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l29, s_i32_2, l27, host)?;
                    ops::i32_store(vm, 0, l24, 32u32, s_i32_1)?;
                    l22 = ops::i32_add(l22, 1i32);
                    continue 'blk_28;
                    break 'blk_28;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l30, host)?;
            l31 = s_i32_0;
            l32 = 0i32;
            'blk_34: {
                'blk_35: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l32, l31) != 0 {
                        break 'blk_34;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l32, host)?;
                    l34 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_1, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l26, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l26, host)?;
                    'blk_36: {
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
                    'blk_37: {
                        'blk_38: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l38, l37) != 0 {
                                break 'blk_37;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l36, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, s_i32_1, host)?;
                            l40 = s_i32_0;
                            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l40, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                            'blk_39: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l40, host)?;
                            'blk_40: {
                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            ops::i32_store(vm, 0, l39, 12u32, l40)?;
                            l38 = ops::i32_add(l38, 1i32);
                            continue 'blk_38;
                            break 'blk_38;
                        }
                    }
                    l32 = ops::i32_add(l32, 1i32);
                    continue 'blk_35;
                    break 'blk_35;
                }
            }
            l32 = 0i32;
            'blk_41: {
                'blk_42: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l32, l31) != 0 {
                        break 'blk_41;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l32, host)?;
                    l34 = s_i32_0;
                    l41 = 0i32;
                    l33 = 0i32;
                    'blk_43: {
                        'blk_44: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l33, l31) != 0 {
                                break 'blk_43;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l33, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 16u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l34, 20u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l35, 16u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l35, 20u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host)?;
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    l41 = ops::i32_add(l41, 1i32);
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l34, l35, host)?;
                                    'blk_46: {
                                        if ops::i32_and(ops::i32_ne(l32, l33), s_i32_1) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                }
                            }
                            l33 = ops::i32_add(l33, 1i32);
                            continue 'blk_44;
                            break 'blk_44;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 48i32, host)?;
                    l42 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l42, 4i32, 1717529715i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l42, 3i32, 7167854i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l42, l1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_47: {
                        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l42, 95i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l3, 4u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l42, s_i32_1, s_i32_2, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l42, 95i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l34, 16u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l34, 20u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l42, s_i32_1, s_i32_2, host)?;
                    'blk_48: {
                        if ops::i32_gt_u(l41, 1i32) != 0 {
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l42, 2i32, 24415i32, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l36, host)?;
                            l37 = s_i32_0;
                            'blk_49: {
                                if ops::i32_eqz(l37) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l42, 48i32, host)?;
                                } else {
                                    l38 = 0i32;
                                    'blk_50: {
                                        'blk_51: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l38, l37) != 0 {
                                                break 'blk_50;
                                            }
                                            'blk_52: {
                                                if ops::i32_gt_u(l38, 0i32) != 0 {
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 17usize, l42, 2i32, 24415i32, host)?;
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l36, l38, host)?;
                                            l39 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l39, 12u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l42, s_i32_1, host)?;
                                            l38 = ops::i32_add(l38, 1i32);
                                            continue 'blk_51;
                                            break 'blk_51;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_1, s_i32_2, host)?;
                    ops::i32_store(vm, 0, l34, 36u32, s_i32_1)?;
                    l32 = ops::i32_add(l32, 1i32);
                    continue 'blk_42;
                    break 'blk_42;
                }
            }
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_26;
            break 'blk_26;
        }
    }
    l1 = 0i32;
    'blk_53: {
        'blk_54: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1, l0) != 0 {
                break 'blk_53;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_55: {
                if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
                    l2 = ops::i32_add(l1, 1i32);
                    'blk_56: {
                        'blk_57: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l2, l0) != 0 {
                                break 'blk_56;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l2, host)?;
                            'blk_58: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l2, host)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l3, 16u32)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l20, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l44, host)?;
                                    l45 = s_i32_0;
                                    l22 = 0i32;
                                    'blk_59: {
                                        'blk_60: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l22, l21) != 0 {
                                                break 'blk_59;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l22, host)?;
                                            l24 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                                            'blk_61: {
                                                if s_i32_0 != 0 {
                                                    l23 = 0i32;
                                                    'blk_62: {
                                                        'blk_63: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l23, l45) != 0 {
                                                                break 'blk_62;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l44, l23, host)?;
                                                            l25 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l24, 16u32)?;
                                                            s_i32_2 = ops::i32_load(vm, 0, l24, 20u32)?;
                                                            s_i32_3 = ops::i32_load(vm, 0, l25, 16u32)?;
                                                            s_i32_4 = ops::i32_load(vm, 0, l25, 20u32)?;
                                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                                                            'blk_64: {
                                                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                                                    return Err(WasmTrap::Unreachable);
                                                                }
                                                            }
                                                            l23 = ops::i32_add(l23, 1i32);
                                                            continue 'blk_63;
                                                            break 'blk_63;
                                                        }
                                                    }
                                                }
                                            }
                                            l22 = ops::i32_add(l22, 1i32);
                                            continue 'blk_60;
                                            break 'blk_60;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                                    l30 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l30, host)?;
                                    l31 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l4, 20u32)?;
                                    l46 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l46, host)?;
                                    l47 = s_i32_0;
                                    l32 = 0i32;
                                    'blk_65: {
                                        'blk_66: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l32, l31) != 0 {
                                                break 'blk_65;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l32, host)?;
                                            l34 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                                            'blk_67: {
                                                if s_i32_0 != 0 {
                                                    l33 = 0i32;
                                                    'blk_68: {
                                                        'blk_69: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l33, l47) != 0 {
                                                                break 'blk_68;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l46, l33, host)?;
                                                            l35 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l34, 16u32)?;
                                                            s_i32_2 = ops::i32_load(vm, 0, l34, 20u32)?;
                                                            s_i32_3 = ops::i32_load(vm, 0, l35, 16u32)?;
                                                            s_i32_4 = ops::i32_load(vm, 0, l35, 20u32)?;
                                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                                                            'blk_70: {
                                                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l34, 24u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l35, 24u32)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_1, host)?;
                                                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l34, l35, host)?;
                                                                    'blk_71: {
                                                                        if ops::i32_or(s_i32_0, s_i32_1) != 0 {
                                                                            return Err(WasmTrap::Unreachable);
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            l33 = ops::i32_add(l33, 1i32);
                                                            continue 'blk_69;
                                                            break 'blk_69;
                                                        }
                                                    }
                                                }
                                            }
                                            l32 = ops::i32_add(l32, 1i32);
                                            continue 'blk_66;
                                            break 'blk_66;
                                        }
                                    }
                                }
                            }
                            l2 = ops::i32_add(l2, 1i32);
                            continue 'blk_57;
                            break 'blk_57;
                        }
                    }
                }
            }
            l1 = ops::i32_add(l1, 1i32);
            continue 'blk_54;
            break 'blk_54;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_dd1241fe6cf1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                            l11 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l11, l0) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l10, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l11, s_i32_1, s_i32_2, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, 1i32, l3, l4, host)?;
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
                                    l11 = ops::i32_add(l11, 1i32);
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 24u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, l3, l4, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l11 = 0i32;
                            'blk_12: {
                                'blk_13: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l11, l0) != 0 {
                                        break 'blk_12;
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l10, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l11, s_i32_1, s_i32_2, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_3 = ops::i32_load(vm, 0, l10, 8u32)?;
                                            s_i32_4 = ops::i32_load(vm, 0, l10, 12u32)?;
                                            s_i32_5 = ops::i32_load(vm, 0, l10, 16u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, s_i32_3, s_i32_4, s_i32_5, host)?;
                                            l12 = s_i32_0;
                                            'blk_15: {
                                                if l12 != 0 {
                                                    'blk_16: {
                                                        if ops::i32_and(l5, ops::i32_ne(l5, l12)) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                    l5 = l12;
                                                }
                                            }
                                        }
                                    }
                                    l11 = ops::i32_add(l11, 1i32);
                                    continue 'blk_13;
                                    break 'blk_13;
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
    'blk_17: {
        if ops::i32_and(l2, ops::i32_eqz(l5)) != 0 {
            l11 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l11, l0) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l11, 1i32, l1, 1i32, l3, l4, host)?;
                    l12 = s_i32_0;
                    'blk_20: {
                        if l12 != 0 {
                            'blk_21: {
                                if ops::i32_and(l5, ops::i32_ne(l5, l12)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l5 = l12;
                        }
                    }
                    l11 = ops::i32_add(l11, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
        }
    }
    'blk_22: {
        if ops::i32_eqz(l5) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_80919163decd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                            l12 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l12, l0) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l11, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l12, s_i32_1, s_i32_2, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, 1i32, l2, l3, l4, l5, host)?;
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
                                    l12 = ops::i32_add(l12, 1i32);
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 20u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 24u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, l2, l3, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l12 = 0i32;
                            'blk_12: {
                                'blk_13: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l12, l0) != 0 {
                                        break 'blk_12;
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l11, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l12, s_i32_1, s_i32_2, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_2 = ops::i32_load(vm, 0, l11, 8u32)?;
                                            s_i32_3 = ops::i32_load(vm, 0, l11, 12u32)?;
                                            s_i32_4 = ops::i32_load(vm, 0, l11, 16u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, s_i32_2, s_i32_3, s_i32_4, l4, l5, host)?;
                                            l13 = s_i32_0;
                                            'blk_15: {
                                                if l13 != 0 {
                                                    'blk_16: {
                                                        if ops::i32_and(l6, ops::i32_ne(l6, l13)) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                    l6 = l13;
                                                }
                                            }
                                        }
                                    }
                                    l12 = ops::i32_add(l12, 1i32);
                                    continue 'blk_13;
                                    break 'blk_13;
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
    'blk_17: {
        if ops::i32_and(l1, ops::i32_eqz(l6)) != 0 {
            l12 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l0) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, l12, 1i32, 1i32, l2, l3, l4, l5, host)?;
                    l13 = s_i32_0;
                    'blk_20: {
                        if l13 != 0 {
                            'blk_21: {
                                if ops::i32_and(l6, ops::i32_ne(l6, l13)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            l6 = l13;
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
        }
    }
    'blk_22: {
        if ops::i32_eqz(l6) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    return Ok(l6);
    }

}
