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

//! Generated native Rust WebAssembly substitute chunk `85899_97792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_21f91789f452(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l1, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1114382i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_2: {
                if ops::i32_ne(s_i32_0, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l5 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    'blk_5: {
                        if ops::i32_ge_u(l8, l7) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l8, host)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l8, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l5, l6, s_i32_2, s_i32_3, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            break 'blk_3;
                        }
                    }
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            vm.set_mapped_i32(g_map, 1usize, l4)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_c3c38438e718(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    l8 = ops::i32_add(l0, l1);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l8, host)?;
    l12 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l10 = ops::i32_add(l0, l12);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l8, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l10, l8, host)?;
    l12 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1114422i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l10, l8, 1114422i32, 1114423i32, host)?;
            l10 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l17, l0, ops::i32_sub(l10, l0), host)?;
    l9 = ops::i32_sub(l8, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l9, l8, host)?;
    l12 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1114373i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l10, l9, host)?;
            l12 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l13 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l17, l10, l12, host)?;
            l10 = ops::i32_add(l10, l12);
            'blk_6: {
                if ops::i32_and(ops::i32_ge_u(l13, 1114759i32), ops::i32_lt_u(l13, 1115015i32)) != 0 {
                    l14 = ops::i32_sub(l13, 1114759i32);
                    'blk_7: {
                        if ops::i32_and(ops::i32_ge_u(l14, 2i32), ops::i32_le_u(l14, 4i32)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l9, host)?;
                            l11 = s_i32_0;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l17, l10, ops::i32_sub(l11, l10), host)?;
                            l10 = l11;
                        } else {
                            'blk_8: {
                                if ops::i32_or(ops::i32_or(ops::i32_eq(l14, 16i32), ops::i32_eq(l14, 18i32)), ops::i32_eq(l14, 210i32)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l10, l9, l3, l4, host)?;
                                    l15 = s_i32_0;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, l15, host)?;
                                    l16 = s_i32_0;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l17, ops::i64_extend_i32_u(l16), host)?;
                                } else {
                                    'blk_9: {
                                        if ops::i32_or(ops::i32_eq(l14, 35i32), ops::i32_eq(l14, 36i32)) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l10, l9, l6, l7, host)?;
                                            l15 = s_i32_0;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                            l10 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l5, l15, host)?;
                                            l16 = s_i32_0;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 7usize, l17, ops::i64_extend_i32_u(l16), host)?;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_or(ops::i32_or(ops::i32_eq(l14, 12i32), ops::i32_eq(l14, 13i32)), ops::i32_or(ops::i32_and(ops::i32_ge_u(l14, 32i32), ops::i32_le_u(l14, 34i32)), ops::i32_and(ops::i32_ge_u(l14, 63i32), ops::i32_le_u(l14, 68i32)))) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                    l10 = s_i32_0;
                                                } else {
                                                    'blk_11: {
                                                        if ops::i32_eq(l14, 14i32) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l10, l9, 1114422i32, 1114423i32, host)?;
                                                            l11 = s_i32_0;
                                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l17, l10, ops::i32_sub(l11, l10), host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l11, l9, l17, host)?;
                                                            l10 = s_i32_0;
                                                        } else {
                                                            'blk_12: {
                                                                if ops::i32_or(ops::i32_eq(l14, 17i32), ops::i32_eq(l14, 19i32)) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                                    l10 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                                    l10 = s_i32_0;
                                                                } else {
                                                                    'blk_13: {
                                                                        if ops::i32_eq(l14, 28i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l9, host)?;
                                                                            l11 = s_i32_0;
                                                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 4usize, l17, l10, ops::i32_sub(l11, l10), host)?;
                                                                            l10 = l11;
                                                                        } else {
                                                                            'blk_14: {
                                                                                if ops::i32_and(ops::i32_ge_u(l14, 40i32), ops::i32_le_u(l14, 62i32)) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                                                    l10 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                                                    l10 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                                                                    l10 = s_i32_0;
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
                        if ops::i32_and(ops::i32_ge_u(l13, 1115271i32), ops::i32_lt_u(l13, 1115527i32)) != 0 {
                            l14 = ops::i32_sub(l13, 1115271i32);
                            'blk_16: {
                                if ops::i32_or(ops::i32_or(ops::i32_eq(l14, 8i32), ops::i32_eq(l14, 10i32)), ops::i32_or(ops::i32_eq(l14, 12i32), ops::i32_eq(l14, 14i32))) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                    l10 = s_i32_0;
                                } else {
                                    'blk_17: {
                                        if ops::i32_or(ops::i32_or(ops::i32_eq(l14, 9i32), ops::i32_eq(l14, 11i32)), ops::i32_or(ops::i32_eq(l14, 13i32), ops::i32_and(ops::i32_ge_u(l14, 15i32), ops::i32_le_u(l14, 17i32)))) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l10, l9, l17, host)?;
                                            l10 = s_i32_0;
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
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, 1114373i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    vm.set_mapped_i32(g_map, 2usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_eb4ee661b118(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    'blk_1: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            return Ok(ops::i32_sub(s_i32_0, 1i32));
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 98i32, l1, host)?;
    l21 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    l3 = ops::i32_add(l2, s_i32_1);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 1116039i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l4 = ops::i32_add(l2, l6);
    l5 = ops::i32_sub(l3, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l3, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1116040i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 1114372i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l22, host)?;
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 3usize, l25, l4, ops::i32_sub(l5, l4), host)?;
            ops::i32_store(vm, 0, l0, 28u32, ops::i32_add(l25, 1i32))?;
            return Ok(l25);
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_5: {
        if ops::i32_ne(s_i32_0, 1114671i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l4 = ops::i32_add(l4, l6);
    l5 = ops::i32_sub(l5, 4i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, ops::i32_add(l5, 4i32), host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_6: {
        if ops::i32_ne(s_i32_0, 1114672i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_7: {
        if ops::i32_eq(s_i32_0, 1114118i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, 1114118i32, 1114119i32, host)?;
            l4 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, 4i32, 1852399981i64, 0i64, host)?;
    l23 = s_i32_0;
    l26 = -1i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l5) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_10: {
                if ops::i32_ne(s_i32_0, 1114626i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l4 = ops::i32_add(l4, l6);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l5, host)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l17 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l18 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_11: {
                if ops::i32_ne(s_i32_0, 1114424i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l4 = ops::i32_add(l4, l6);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l7 = s_i32_0;
            'blk_12: {
                if ops::i32_eq(l7, 1114118i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, 1114118i32, 1114119i32, host)?;
                    l20 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l9, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l10, l18, host)?;
                    s_i32_3 = ops::i32_load(vm, 0, l19, 0u32)?;
                    s_i32_4 = ops::i32_load(vm, 0, l19, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l17, l18, s_i32_3, s_i32_4, l4, ops::i32_sub(l20, l4), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l8, s_i32_1, host)?;
                    l4 = l20;
                } else {
                    'blk_13: {
                        if ops::i32_ne(l7, 1114372i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l5, 1114372i32, 1114373i32, host)?;
                    l20 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l12, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, l18, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l17, l18, l23, 4i32, host)?;
                    l24 = s_i32_0;
                    'blk_14: {
                        if l24 != 0 {
                            l17 = l21;
                            l18 = l22;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l17, l18, host)?;
                    l25 = s_i32_0;
                    'blk_15: {
                        if ops::i32_lt_s(l25, 0i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l17, l18, host)?;
                            l25 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, l25, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l15, l4, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, ops::i32_sub(l20, l4), host)?;
                        }
                    }
                    'blk_16: {
                        if l24 != 0 {
                            l26 = l25;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l25, host)?;
                    l4 = l20;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_17: {
                if ops::i32_ne(s_i32_0, 1114627i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l4 = ops::i32_add(l4, l6);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_18: {
        'blk_19: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_18;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l15, l29, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l16, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, l11, l12, l13, l8, l9, l10, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l14, l29, host)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, l27, s_i32_2, host)?;
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_19;
            break 'blk_19;
        }
    }
    'blk_20: {
        if ops::i32_lt_s(l26, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    ops::i32_store(vm, 0, l0, 28u32, ops::i32_add(l26, 1i32))?;
    return Ok(l26);
    }

}
