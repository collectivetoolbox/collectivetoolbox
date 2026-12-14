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

//! Generated native Rust WebAssembly substitute chunk `85900_43292_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_0b4bb018ead0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 4i64) != 0 {
            l2 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l1, 2i64), l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l1, 1i64), l14, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_be1ad7e373d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    l3 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l2, l1) != 0 {
                            l2 = l1;
                        } else {
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l9 = 1i32;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l2, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_11;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_13: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    l2 = ops::i64_add(l2, 1i64);
                                    break 'blk_11;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, s_i32_2, s_i32_3, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l2, s_i32_2, s_i32_3, host)?;
                    l2 = s_i64_0;
                    l3 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            'blk_16: {
                if ops::i32_ne(l8, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, 0i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l13 = 1i32;
                            return Ok(l13);
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    l3 = ops::i32_eq(l8, s_i32_1);
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
            l14 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            'blk_18: {
                if ops::i32_ne(l14, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l14, l3, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    return Ok(l15);
                } else {
                }
            }
            l3 = 0i32;
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 0i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_766c7cced40b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 16i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = l0;
    l4 = 0i64;
    l5 = 8i64;
    'blk_2: {
        if ops::i64_le_u(l4, l5) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i64_le_u(l5, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l3, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, -5798225140317777676i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l15, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l16 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l16) != 0 {
            l17 = 0i32;
            return Ok(l17);
        } else {
        }
    }
    l18 = l0;
    l19 = ops::i64_sub(l1, 8i64);
    l20 = l1;
    'blk_6: {
        if ops::i64_le_u(l19, l20) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            s_i32_0 = ops::i64_le_u(l20, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l18, l19, l20, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            s_i32_0 = l23;
        } else {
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
            s_i32_0 = l27;
        }
    }
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l29 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, -8602278857622908684i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l29, l30, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l31 = s_i32_0;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_5366ab87db95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            l2 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l6, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l7 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l7, 0i32) != 0 {
            l8 = 0i32;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_7;
            }
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l13, s_i32_1) != 0 {
                    l9 = ops::i64_add(l9, 2i64);
                    'blk_10: {
                        if ops::i64_gt_u(l9, l1) != 0 {
                            l14 = 0i32;
                            return Ok(l14);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eq(l13, l7) != 0 {
                            l15 = ops::i64_eq(ops::i64_add(l9, 1i64), l1);
                            return Ok(l15);
                        } else {
                            l9 = ops::i64_add(l9, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l16 = 0i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_51fd3caf619d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 3i64) != 0 {
            l2 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l1)) != 0 {
                break 'blk_3;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l11, s_i32_1) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l7, l1) != 0 {
                            l12 = 0i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l11, s_i32_1) != 0 {
                            l13 = ops::i64_eq(ops::i64_add(l7, 1i64), l1);
                            return Ok(l13);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l11, s_i32_1) != 0 {
                                    l14 = 0i32;
                                    return Ok(l14);
                                } else {
                                    l7 = ops::i64_add(l7, 1i64);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l15 = 0i32;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_b082e27d0deb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
        } else {
            s_i32_0 = l0;
        }
    }
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    l4 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
                l9 = s_i32_0;
                l10 = 0i64;
                l11 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l12 = s_i32_1;
                ops::i64_store(vm, 0, l12, 0u32, l10)?;
                ops::i64_store(vm, 0, l12, 8u32, l11)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, l12, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l13 = 128i64;
                        l14 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l15 = s_i32_1;
                        ops::i64_store(vm, 0, l15, 0u32, l13)?;
                        ops::i64_store(vm, 0, l15, 8u32, l14)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l9, l15, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
                        l16 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 1u32)?;
                                l17 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l17, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 2u32)?;
                                l18 = s_i32_0;
                            }
                        }
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l19 = s_i32_0;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_d281692b140c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                'blk_4: {
                    if ops::i32_eq(l7, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                        'blk_5: {
                            if ops::i32_eq(l7, s_i32_1) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                s_i32_0 = ops::i32_eq(l7, s_i32_1);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l6, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_2a2b0cd219a0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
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
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 2319414496527074336i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l12, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l12, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l12, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l6)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l16, l2) != 0 {
            l17 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 3328220813058065440i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 2319695971503785006i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l23, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l23, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l23, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l23, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l17)?;
            ops::i32_store(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    l27 = 1114112i64;
    l28 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_2;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l30, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l31 = 1i64;
            vm.deduct_1(host)?;
            l16 = ops::i64_add(l16, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l16, l2) != 0 {
                            s_i32_0 = ops::i64_gt_u(l31, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l32 = 1114112i64;
                    l33 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_2;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l34, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l35 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l35, s_i32_1) != 0 {
                            l16 = ops::i64_add(l16, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l35, s_i32_1) != 0 {
                                    l31 = ops::i64_add(l31, 1i64);
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l35, s_i32_1) != 0 {
                                            l31 = ops::i64_sub(l31, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l16 = ops::i64_add(l16, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_11: {
                if ops::i64_gt_u(l31, 0i64) != 0 {
                    l36 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    l39 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l42, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l42, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l42, 32u32, 2320257821945578542i64)?;
                    ops::i32_store8(vm, 0, l42, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l42, 41u32, 121i32)?;
                    ops::i32_store8(vm, 0, l42, 42u32, 112i32)?;
                    ops::i32_store8(vm, 0, l42, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l43 = s_i32_1;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 2338042638363879456i64)?;
                    ops::i32_store8(vm, 0, l43, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l43, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l43, 26u32, 115i32)?;
                    ops::i32_store8(vm, 0, l43, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l43, 28u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l42, l43, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l44 = s_i32_1;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 8389754637776527461i64)?;
                    ops::i32_store8(vm, 0, l44, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 25u32, 102i32)?;
                    ops::i32_store8(vm, 0, l44, 26u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l44, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l44, 29u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l44, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l36)?;
                    ops::i32_store(vm, 0, l46, 4u32, l41)?;
                    ops::i32_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    l16 = ops::i64_add(l16, 1i64);
                } else {
                }
            }
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l48 = s_i32_0;
    l49 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l2)) != 0 {
                break 'blk_13;
            }
            l50 = 1114112i64;
            l51 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_2;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l52, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l53, host)?;
            l54 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l54, s_i32_1) != 0 {
                    l16 = ops::i64_add(l16, 1i64);
                    l49 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_16: {
                if ops::i32_eq(l54, s_i32_1) != 0 {
                    l55 = ops::i64_add(l16, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l55, l2) != 0 {
                            l56 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            l59 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store(vm, 0, l60, 0u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            l61 = l60;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l62, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l62, 32u32, 2334382385932429600i64)?;
                            ops::i32_store8(vm, 0, l62, 40u32, 91i32)?;
                            ops::i32_store8(vm, 0, l62, 41u32, 105i32)?;
                            ops::i32_store8(vm, 0, l62, 42u32, 100i32)?;
                            ops::i32_store8(vm, 0, l62, 43u32, 101i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l63 = s_i32_1;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 8i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 8i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 6733555896236471406i64)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l62, l63, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, l56)?;
                            ops::i32_store(vm, 0, l65, 4u32, l61)?;
                            ops::i32_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            return Ok(l66);
                        } else {
                        }
                    }
                    l67 = 1114112i64;
                    l68 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l69 = s_i32_2;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l55, l69, host)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l70, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            l71 = ops::i64_add(l16, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l71, l2) != 0 {
                                    l72 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    l74 = l73;
                                    l75 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, l74)?;
                                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                    l77 = l76;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                    ops::i32_store(vm, 0, l78, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l78, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l78, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l78, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    vm.deduct_1(host)?;
                                    l79 = s_i32_1;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l79, 16u32, 7152877783871678049i64)?;
                                    ops::i32_store8(vm, 0, l79, 24u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l79, 25u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l79, 26u32, 50i32)?;
                                    ops::i32_store8(vm, 0, l79, 27u32, 51i32)?;
                                    ops::i32_store8(vm, 0, l79, 28u32, 57i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l78, l79, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                                    l80 = s_i32_1;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l80, 16u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l80, 24u32, 7379557481919572315i64)?;
                                    ops::i32_store8(vm, 0, l80, 32u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l80, 33u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l80, 34u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l80, 35u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l80, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l72)?;
                                    ops::i32_store(vm, 0, l82, 4u32, l77)?;
                                    ops::i32_store(vm, 0, l82, 8u32, l81)?;
                                    l83 = l82;
                                    return Ok(l83);
                                } else {
                                }
                            }
                            l84 = 1114112i64;
                            l85 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l86 = s_i32_3;
                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l71, l86, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, s_i32_1, host)?;
                            l16 = ops::i64_add(l71, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, l70, host)?;
                            l16 = ops::i64_add(l55, 1i64);
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_20: {
                        if ops::i32_eq(l54, s_i32_1) != 0 {
                            l87 = ops::i64_add(l16, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l87, l2) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    l91 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, l90)?;
                                    ops::i64_store(vm, 0, l92, 8u32, l91)?;
                                    l93 = l92;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                    ops::i32_store(vm, 0, l94, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l94, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l94, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l94, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l94, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l94, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l94, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l94, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l94, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l94, host)?;
                                    l95 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store(vm, 0, l96, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l96, 4u32, l93)?;
                                    ops::i32_store(vm, 0, l96, 8u32, l95)?;
                                    l97 = l96;
                                    return Ok(l97);
                                } else {
                                }
                            }
                            l98 = 1114112i64;
                            l99 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l100 = s_i32_3;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l87, l100, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, s_i32_1, host)?;
                            l16 = ops::i64_add(l87, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l48, l53, host)?;
                            l16 = ops::i64_add(l16, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l48, host)?;
    l101 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l49) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l102 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            l104 = l103;
            l105 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 62i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l108, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l108, 24u32, 8101242494742634596i64)?;
            ops::i64_store(vm, 0, l108, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l108, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l108, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l108, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l108, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l108, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l108, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l108, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l108, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l108, host)?;
            l109 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l110 = s_i32_0;
            ops::i32_store(vm, 0, l110, 0u32, l102)?;
            ops::i32_store(vm, 0, l110, 4u32, l107)?;
            ops::i32_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            return Ok(l111);
        } else {
        }
    }
    l112 = 0i32;
    l113 = l101;
    l114 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    l116 = l115;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
    l118 = l117;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l119 = s_i32_0;
    ops::i32_store(vm, 0, l119, 0u32, l112)?;
    ops::i32_store(vm, 0, l119, 4u32, l116)?;
    ops::i32_store(vm, 0, l119, 8u32, l118)?;
    l120 = l119;
    return Ok(l120);
    }

    #[inline(never)]
    pub fn f_00d25e39b88f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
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
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l4, l3) != 0 {
                            l4 = l3;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l9 = ops::i64_add(l4, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l9, l3) != 0 {
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 3i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l13 = s_i64_0;
                    l4 = ops::i64_add(l4, l13);
                    'blk_8: {
                        if ops::i64_gt_u(l4, l3) != 0 {
                            l4 = l3;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            'blk_9: {
                if ops::i32_eq(l8, l2) != 0 {
                    l14 = l4;
                    return Ok(l14);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l15 = l4;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_d272c55d4653(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    l8 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l9;
    l11 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l12 = s_i32_0;
    l13 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, l4)?;
    ops::i32_store(vm, 0, l15, 4u32, l5)?;
    ops::i32_store(vm, 0, l15, 8u32, l7)?;
    ops::i32_store8(vm, 0, l15, 12u32, l8)?;
    ops::i32_store(vm, 0, l15, 16u32, l10)?;
    ops::i32_store8(vm, 0, l15, 20u32, l11)?;
    ops::i32_store(vm, 0, l15, 24u32, l12)?;
    ops::i32_store8(vm, 0, l15, 28u32, l13)?;
    ops::i32_store(vm, 0, l15, 32u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_72673f8269ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = ops::i64_and(s_i64_0, 63i64);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    l4 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l13 = s_i32_0;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
                    l18 = s_i32_0;
                    'blk_5: {
                        s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l1, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                                l19 = s_i32_0;
                                return Ok(l19);
                            } else {
                            }
                        }
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_2b747738338f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = ops::i64_and(s_i64_0, 63i64);
    l5 = l3;
    l6 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l18 = s_i32_0;
    l19 = 0i32;
    l20 = l17;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l25 = l1;
                        l26 = l2;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l27 = s_i32_1;
                        ops::i32_store(vm, 0, l27, 0u32, l25)?;
                        ops::i32_store8(vm, 0, l27, 4u32, l26)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l27, host)?;
                        l19 = 1i32;
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l24, host)?;
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    'blk_7: {
        if ops::i32_eqz(l19) != 0 {
            l28 = l1;
            l29 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, l28)?;
            ops::i32_store8(vm, 0, l30, 4u32, l29)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l30, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 64i64, host)?;
    l31 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l31, l3, host)?;
    l32 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l18, host)?;
    l33 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
    'blk_8: {
        if ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l31, l32, l33, host)?;
            l34 = 1i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store8(vm, 0, l36, 1u32, l35)?;
            s_i32_0 = l36;
        } else {
            l37 = 0i32;
            l38 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
            ops::i32_store8(vm, 0, l39, 1u32, l38)?;
            s_i32_0 = l39;
        }
    }
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 1u32)?;
            l41 = s_i32_0;
        }
    }
    l42 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l31, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
    l44 = s_i32_0;
    vm.memory_copy(0, 0, l44, l42, 36i32, host)?;
    ops::i32_store(vm, 0, l44, 4u32, l43)?;
    l45 = l44;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_04bd7f0e7ef1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 3i64), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if l2 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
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
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_289f6b7704d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i32;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l3)?;
            ops::i32_store(vm, 0, l10, 4u32, l7)?;
            ops::i32_store8(vm, 0, l10, 8u32, l8)?;
            ops::i64_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l14, host)?;
    l15 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l16, l2) != 0 {
                    l17 = 0i32;
                    l18 = 1114112i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    l22 = 1i32;
                    l23 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l17)?;
                    ops::i32_store(vm, 0, l24, 4u32, l21)?;
                    ops::i32_store8(vm, 0, l24, 8u32, l22)?;
                    ops::i64_store(vm, 0, l24, 16u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            l26 = 1i32;
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_2;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l29, host)?;
            l30 = s_i32_0;
            l31 = 1i32;
            l32 = ops::i64_add(l16, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l26)?;
            ops::i32_store(vm, 0, l33, 4u32, l30)?;
            ops::i32_store8(vm, 0, l33, 8u32, l31)?;
            ops::i64_store(vm, 0, l33, 16u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l35 = 0i32;
            l36 = 1114112i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            l40 = 0i32;
            l41 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l35)?;
            ops::i32_store(vm, 0, l42, 4u32, l39)?;
            ops::i32_store8(vm, 0, l42, 8u32, l40)?;
            ops::i64_store(vm, 0, l42, 16u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = 1i32;
    l45 = l15;
    l46 = 0i32;
    l47 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l48 = s_i32_0;
    ops::i32_store8(vm, 0, l48, 0u32, l44)?;
    ops::i32_store(vm, 0, l48, 4u32, l45)?;
    ops::i32_store8(vm, 0, l48, 8u32, l46)?;
    ops::i64_store(vm, 0, l48, 16u32, l47)?;
    l49 = l48;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_c4678fd8949a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_and(l1, 63i64);
    l4 = l0;
    l5 = l3;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_5: {
                        s_i64_0 = ops::i64_load(vm, 0, l19, 0u32)?;
                        'blk_6: {
                            if ops::i64_eq(s_i64_0, l1) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l2, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l20 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                                l21 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l22 = s_i32_0;
                                ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                                ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                l23 = l22;
                                return Ok(l23);
                            } else {
                            }
                        }
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l28)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_0dfa973f1bf3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_and(l1, 63i64);
    l5 = l0;
    l6 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        } else {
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
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l17, host)?;
    l19 = l1;
    l20 = l2;
    l21 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l19)?;
    ops::i32_store(vm, 0, l22, 8u32, l20)?;
    ops::i32_store(vm, 0, l22, 12u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l22, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 64i64, host)?;
    l23 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l23, l0, host)?;
    l24 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    l25 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 7usize, l23, l24, l25, host)?;
            l26 = 1i32;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l26)?;
            ops::i32_store8(vm, 0, l28, 1u32, l27)?;
            s_i32_0 = l28;
        } else {
            l29 = 0i32;
            l30 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store8(vm, 0, l31, 1u32, l30)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 1u32)?;
            l33 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
    l34 = s_i32_0;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_8b0a2093f3db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 28u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l3)?;
    ops::i32_store(vm, 0, l5, 20u32, l4)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, 0i32, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l1, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_21e751d93415(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 1i32;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 4u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l11, 18u32, 136i32)?;
            ops::i32_store8(vm, 0, l11, 19u32, 134i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l11, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l12 = l0;
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 48i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l14, 16u32, 8602282246972600136i64)?;
                    ops::i64_store(vm, 0, l14, 24u32, 7142823840890119968i64)?;
                    ops::i64_store(vm, 0, l14, 32u32, 8388354980832178273i64)?;
                    ops::i64_store(vm, 0, l14, 40u32, 7234304299308949625i64)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l16, 4u32, l13)?;
                    ops::i32_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l19 = l0;
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 51i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 35i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 35i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 7358959119379996772i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 2339445674240470898i64)?;
                    ops::i64_store(vm, 0, l21, 40u32, 8462580807739994727i64)?;
                    ops::i32_store8(vm, 0, l21, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l21, 49u32, 114i32)?;
                    ops::i32_store8(vm, 0, l21, 50u32, 121i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l21, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l23, 4u32, l20)?;
                    ops::i32_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    return Ok(l24);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l25, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = l0;
                    l27 = 0i32;
                    l28 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l26)?;
                    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    return Ok(l30);
                } else {
                }
            }
            l31 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l3, l2, l25, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l33 = s_i32_0;
            vm.memory_copy(0, 0, l33, l31, 36i32, host)?;
            ops::i32_store(vm, 0, l33, 0u32, l32)?;
            l34 = l33;
            l35 = 1i32;
            l36 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l34)?;
            ops::i32_store8(vm, 0, l37, 4u32, l35)?;
            ops::i32_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = l37;
        }
    }
    l38 = s_i32_0;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_d6a9537416d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 20u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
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
            ops::i32_store(vm, 0, l8, 0u32, l1)?;
            ops::i32_store8(vm, 0, l8, 4u32, l2)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    l10 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    l11 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    l12 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l13, 16u32, l10)?;
    ops::i32_store(vm, 0, l13, 20u32, l11)?;
    ops::i32_store(vm, 0, l13, 24u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l15 = s_i32_0;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l15)?;
            ops::i32_store8(vm, 0, l20, 4u32, l16)?;
            ops::i32_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l23 = 1114112i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l22, 0i64, l25, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l26 = s_i32_0;
            l27 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l26)?;
            ops::i32_store8(vm, 0, l32, 4u32, l27)?;
            ops::i32_store(vm, 0, l32, 8u32, l29)?;
            ops::i32_store(vm, 0, l32, 12u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l22, 0i64, l36, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l37 = s_i32_0;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 54i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 8243593340033048676i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 7310575259401875553i64)?;
            ops::i64_store(vm, 0, l41, 40u32, 7309940791028313458i64)?;
            ops::i32_store8(vm, 0, l41, 48u32, 115i32)?;
            ops::i32_store8(vm, 0, l41, 49u32, 112i32)?;
            ops::i32_store8(vm, 0, l41, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l41, 51u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 52u32, 115i32)?;
            ops::i32_store8(vm, 0, l41, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l41, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l37)?;
            ops::i32_store8(vm, 0, l43, 4u32, l38)?;
            ops::i32_store(vm, 0, l43, 8u32, l40)?;
            ops::i32_store(vm, 0, l43, 12u32, l42)?;
            l44 = l43;
            return Ok(l44);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l45 = 1114112i64;
    l46 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l47 = s_i32_2;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l22, 1i64, l47, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l49 = s_i32_0;
    l50 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l51 = s_i32_0;
    vm.memory_copy(0, 0, l51, l49, 36i32, host)?;
    ops::i32_store8(vm, 0, l51, 20u32, l50)?;
    l52 = l51;
    l53 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l54 = s_i32_0;
    vm.memory_copy(0, 0, l54, l52, 36i32, host)?;
    ops::i32_store(vm, 0, l54, 24u32, l53)?;
    l55 = l54;
    l56 = l55;
    l57 = 1i32;
    l58 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 16u32, l58)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, l56)?;
    ops::i32_store8(vm, 0, l63, 4u32, l57)?;
    ops::i32_store(vm, 0, l63, 8u32, l60)?;
    ops::i32_store(vm, 0, l63, 12u32, l62)?;
    l64 = l63;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_e8f7cf44e18f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l4, 16u32, 8079511831818822468i64)?;
            ops::i64_store(vm, 0, l4, 24u32, 8462017702509178473i64)?;
            ops::i64_store(vm, 0, l4, 32u32, 8742366921504682868i64)?;
            ops::i64_store(vm, 0, l4, 40u32, 8028900127108592755i64)?;
            ops::i64_store(vm, 0, l4, 48u32, 7306930285237529443i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l2)?;
            ops::i32_store8(vm, 0, l6, 4u32, l3)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l9;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l10)?;
            ops::i32_store8(vm, 0, l13, 4u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l15 = l9;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 61i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 8223700941521445187i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 4909035153133630309i64)?;
            ops::i64_store(vm, 0, l17, 32u32, 7597607967075475555i64)?;
            ops::i64_store(vm, 0, l17, 40u32, 8317701428867047534i64)?;
            ops::i64_store(vm, 0, l17, 48u32, 2340029507616186484i64)?;
            ops::i32_store8(vm, 0, l17, 56u32, 103i32)?;
            ops::i32_store8(vm, 0, l17, 57u32, 114i32)?;
            ops::i32_store8(vm, 0, l17, 58u32, 97i32)?;
            ops::i32_store8(vm, 0, l17, 59u32, 112i32)?;
            ops::i32_store8(vm, 0, l17, 60u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l15)?;
            ops::i32_store8(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l21 = s_i32_0;
    l22 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l23 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l21, l22, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            s_i32_0 = l25;
        } else {
            l26 = 0i32;
            l27 = 0i64;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l26)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, l33, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l34 = l9;
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 39i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 39i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 2321661928639849284i64)?;
                    ops::i64_store(vm, 0, l36, 24u32, 7305815396256213360i64)?;
                    ops::i64_store(vm, 0, l36, 32u32, 7598807740088280165i64)?;
                    ops::i64_store(vm, 0, l36, 40u32, 7310595060052026742i64)?;
                    ops::i32_store8(vm, 0, l36, 48u32, 109i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l36, 49u32, 32i32)?;
                    ops::i32_store8(vm, 0, l36, 50u32, 103i32)?;
                    ops::i32_store8(vm, 0, l36, 51u32, 114i32)?;
                    ops::i32_store8(vm, 0, l36, 52u32, 97i32)?;
                    ops::i32_store8(vm, 0, l36, 53u32, 112i32)?;
                    ops::i32_store8(vm, 0, l36, 54u32, 104i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l36, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l35)?;
                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, l33, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l40 = l9;
                    l41 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l40)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l41)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 28u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l46 = l9;
            l47 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l46)?;
            ops::i32_store8(vm, 0, l50, 4u32, l47)?;
            ops::i32_store(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    l52 = l9;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l54 = s_i32_0;
    vm.memory_copy(0, 0, l54, l52, 36i32, host)?;
    ops::i32_store(vm, 0, l54, 4u32, l53)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    l57 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l58 = s_i32_0;
    vm.memory_copy(0, 0, l58, l55, 36i32, host)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l61 = s_i32_0;
    vm.memory_copy(0, 0, l61, l59, 36i32, host)?;
    ops::i32_store8(vm, 0, l61, 12u32, l60)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l65 = s_i32_0;
    vm.memory_copy(0, 0, l65, l62, 36i32, host)?;
    ops::i32_store(vm, 0, l65, 16u32, l64)?;
    l66 = l65;
    l67 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l68 = s_i32_0;
    vm.memory_copy(0, 0, l68, l66, 36i32, host)?;
    ops::i32_store8(vm, 0, l68, 28u32, l67)?;
    l69 = l68;
    l70 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l71 = s_i32_0;
    vm.memory_copy(0, 0, l71, l69, 36i32, host)?;
    ops::i32_store(vm, 0, l71, 32u32, l70)?;
    l72 = l71;
    l73 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l74 = s_i32_0;
    vm.memory_copy(0, 0, l74, l72, 36i32, host)?;
    ops::i32_store8(vm, 0, l74, 20u32, l73)?;
    l75 = l74;
    l76 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
    l77 = s_i32_0;
    vm.memory_copy(0, 0, l77, l75, 36i32, host)?;
    ops::i32_store(vm, 0, l77, 24u32, l76)?;
    l78 = l77;
    l79 = l78;
    l80 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l79)?;
    ops::i32_store8(vm, 0, l83, 4u32, l80)?;
    ops::i32_store(vm, 0, l83, 8u32, l82)?;
    l84 = l83;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_195d66e0110e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
    l4 = s_i32_0;
    vm.memory_copy(0, 0, l4, l2, 36i32, host)?;
    ops::i32_store(vm, 0, l4, 0u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_d91378dfa3ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l2)?;
    ops::i32_store(vm, 0, l4, 20u32, l3)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, 0i32, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    l6 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    l7 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l6)?;
    ops::i32_store(vm, 0, l8, 20u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            l12 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l11)?;
            ops::i32_store8(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l17 = 1114112i64;
            l18 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_2;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l16, 0i64, l19, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l20 = s_i32_0;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l20)?;
            ops::i32_store8(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l16, 0i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l26, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l27 = s_i32_0;
            l28 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 8029390882756239460i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 7017296949495752036i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 8102931695414372724i64)?;
            ops::i32_store8(vm, 0, l29, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l29, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l29, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l29, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l27)?;
            ops::i32_store8(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l33 = s_i32_0;
    vm.deduct_1(host)?;
    l34 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l33)?;
    ops::i32_store8(vm, 0, l36, 4u32, l34)?;
    ops::i32_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_55ae8f315d6e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i64 = 0i64;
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            l3 = 1i32;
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
            ops::i32_store(vm, 0, l8, 0u32, l2)?;
            ops::i32_store8(vm, 0, l8, 4u32, l3)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l10 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l20 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l20, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, 0i64, l23, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l24 = 1114112i64;
                    l25 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l26 = s_i32_2;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, ops::i64_sub(l20, 1i64), l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l27 = s_i32_0;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l31, 24u32, 8675375954307194980i64)?;
            ops::i64_store(vm, 0, l31, 32u32, 7308057365108253537i64)?;
            ops::i64_store(vm, 0, l31, 40u32, 8316297072756727918i64)?;
            ops::i32_store8(vm, 0, l31, 48u32, 116i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l27)?;
            ops::i32_store8(vm, 0, l33, 4u32, l28)?;
            ops::i32_store(vm, 0, l33, 8u32, l30)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l35 = s_i32_0;
    l36 = 1i64;
    l37 = ops::i64_sub(l20, 1i64);
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l36, l37)) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l19, l36, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    l39 = s_i32_0;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l43, 24u32, 7021710427606238281i64)?;
                    ops::i64_store(vm, 0, l43, 32u32, 3275352099288064119i64)?;
                    ops::i64_store(vm, 0, l43, 40u32, 7596482329987215220i64)?;
                    ops::i32_store8(vm, 0, l43, 48u32, 115i32)?;
                    ops::i32_store8(vm, 0, l43, 49u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l43, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l40)?;
                    ops::i32_store(vm, 0, l45, 8u32, l42)?;
                    ops::i32_store(vm, 0, l45, 12u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l35, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l38, 16u32)?;
            l36 = s_i64_0;
            'blk_9: {
                if ops::i64_lt_u(l36, l37) != 0 {
                    l47 = 1114112i64;
                    l48 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_2;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, l36, l49, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l50 = s_i32_0;
                            l51 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            l53 = l52;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 35i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 35i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l54, 16u32, 2334956331002456397i64)?;
                            ops::i64_store(vm, 0, l54, 24u32, 7575109760129721156i64)?;
                            ops::i64_store(vm, 0, l54, 32u32, 8675375954307194990i64)?;
                            ops::i64_store(vm, 0, l54, 40u32, 7791302436218757985i64)?;
                            ops::i32_store8(vm, 0, l54, 48u32, 105i32)?;
                            ops::i32_store8(vm, 0, l54, 49u32, 115i32)?;
                            ops::i32_store8(vm, 0, l54, 50u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l54, host)?;
                            l55 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l56, 4u32, l51)?;
                            ops::i32_store(vm, 0, l56, 8u32, l53)?;
                            ops::i32_store(vm, 0, l56, 12u32, l55)?;
                            l57 = l56;
                            return Ok(l57);
                        } else {
                        }
                    }
                    l36 = ops::i64_add(l36, 1i64);
                } else {
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l58 = s_i32_0;
    l59 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l35, host)?;
    l60 = s_i32_0;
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
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_212c138414a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    l5 = l7;
    'blk_1: {
        if l1 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, 0i32, host)?;
            l5 = s_i32_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l9, host)?;
            l5 = s_i32_0;
        }
    }
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    l10 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    l11 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l10)?;
    ops::i32_store(vm, 0, l12, 20u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l12, host)?;
    l5 = s_i32_0;
    l13 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            'blk_4: {
                if ops::i64_gt_u(l13, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    l14 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l15 = s_i32_1;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l15, 16u32, l14)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l15, host)?;
                    l5 = s_i32_0;
                } else {
                }
            }
            l16 = 1114112i64;
            l17 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_3;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l4, l13, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, 1i32, host)?;
            l5 = s_i32_0;
            l13 = ops::i64_add(l13, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    l19 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l20 = s_i32_1;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 16u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l20, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l5, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l22 = s_i32_0;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l22)?;
            ops::i32_store8(vm, 0, l27, 4u32, l23)?;
            ops::i32_store(vm, 0, l27, 8u32, l25)?;
            ops::i32_store(vm, 0, l27, 12u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l30 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_lt_u(l30, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l31 = 1114112i64;
            l32 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_2;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l29, 0i64, l33, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l34 = 1114112i64;
                    l35 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l36 = s_i32_2;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l29, ops::i64_sub(l30, 1i64), l36, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l37 = s_i32_0;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l41 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 8029953832709660772i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 8223699807649756275i64)?;
            ops::i32_store8(vm, 0, l41, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l41, 41u32, 115i32)?;
            ops::i32_store8(vm, 0, l41, 42u32, 112i32)?;
            ops::i32_store8(vm, 0, l41, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l41, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 45u32, 115i32)?;
            ops::i32_store8(vm, 0, l41, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l41, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l37)?;
            ops::i32_store8(vm, 0, l43, 4u32, l38)?;
            ops::i32_store(vm, 0, l43, 8u32, l40)?;
            ops::i32_store(vm, 0, l43, 12u32, l42)?;
            l44 = l43;
            return Ok(l44);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, 8i64, host)?;
    l45 = s_i32_0;
    l46 = 1i64;
    l47 = ops::i64_sub(l30, 1i64);
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l46, l47)) != 0 {
                break 'blk_9;
            }
            l48 = 1114112i64;
            l49 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_2;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l29, l46, l50, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l51 = s_i32_0;
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l55, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l55, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l55, 32u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l55, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l55, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l55, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l55, 43u32, 105i32)?;
                    ops::i32_store8(vm, 0, l55, 44u32, 110i32)?;
                    ops::i32_store8(vm, 0, l55, 45u32, 103i32)?;
                    ops::i32_store8(vm, 0, l55, 46u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l55, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l52)?;
                    ops::i32_store(vm, 0, l57, 8u32, l54)?;
                    ops::i32_store(vm, 0, l57, 12u32, l56)?;
                    l58 = l57;
                    return Ok(l58);
                } else {
                }
            }
            l46 = ops::i64_add(l46, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l29, l46, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l60 = s_i32_0;
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l64, 24u32, 2325063711118880622i64)?;
                    ops::i64_store(vm, 0, l64, 32u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l64, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l64, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l64, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l64, 43u32, 105i32)?;
                    ops::i32_store8(vm, 0, l64, 44u32, 110i32)?;
                    ops::i32_store8(vm, 0, l64, 45u32, 103i32)?;
                    ops::i32_store8(vm, 0, l64, 46u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l64, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l60)?;
                    ops::i32_store8(vm, 0, l66, 4u32, l61)?;
                    ops::i32_store(vm, 0, l66, 8u32, l63)?;
                    ops::i32_store(vm, 0, l66, 12u32, l65)?;
                    l67 = l66;
                    return Ok(l67);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l59, 16u32)?;
            l46 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l29, l46, host)?;
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l69 = s_i32_0;
                    l70 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 55i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 39i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 39i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 2334956330985747232i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 2334097638073917808i64)?;
                    ops::i64_store(vm, 0, l73, 40u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l73, 48u32, 111i32)?;
                    ops::i32_store8(vm, 0, l73, 49u32, 115i32)?;
                    ops::i32_store8(vm, 0, l73, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l73, 51u32, 105i32)?;
                    ops::i32_store8(vm, 0, l73, 52u32, 110i32)?;
                    ops::i32_store8(vm, 0, l73, 53u32, 103i32)?;
                    ops::i32_store8(vm, 0, l73, 54u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l73, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, l69)?;
                    ops::i32_store8(vm, 0, l75, 4u32, l70)?;
                    ops::i32_store(vm, 0, l75, 8u32, l72)?;
                    ops::i32_store(vm, 0, l75, 12u32, l74)?;
                    l76 = l75;
                    return Ok(l76);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l68, 16u32)?;
            l46 = s_i64_0;
            'blk_15: {
                if ops::i64_ge_u(l46, l47) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l77 = 1114112i64;
                    l78 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l79 = s_i32_2;
                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l29, l46, l79, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l80 = s_i32_0;
                    l81 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l84, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l84, 24u32, 7575116357249819460i64)?;
                    ops::i64_store(vm, 0, l84, 32u32, 8029953832709660782i64)?;
                    ops::i32_store8(vm, 0, l84, 40u32, 115i32)?;
                    ops::i32_store8(vm, 0, l84, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l84, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l84, 43u32, 110i32)?;
                    ops::i32_store8(vm, 0, l84, 44u32, 103i32)?;
                    ops::i32_store8(vm, 0, l84, 45u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l84, host)?;
                    l85 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l86, 4u32, l81)?;
                    ops::i32_store(vm, 0, l86, 8u32, l83)?;
                    ops::i32_store(vm, 0, l86, 12u32, l85)?;
                    l87 = l86;
                    return Ok(l87);
                } else {
                }
            }
            l46 = ops::i64_add(l46, 1i64);
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            l88 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l68, 8u32)?;
            l89 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l90 = s_i32_1;
            ops::i32_store(vm, 0, l90, 0u32, l88)?;
            ops::i32_store(vm, 0, l90, 4u32, l89)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l45, l90, host)?;
            'blk_17: {
                if ops::i64_lt_u(l46, l47) != 0 {
                    l91 = 1114112i64;
                    l92 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l93 = s_i32_2;
                    ops::i64_store(vm, 0, l93, 0u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l29, l46, l93, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                            l94 = s_i32_0;
                            l95 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 30i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 30i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l98, 16u32, 2334956331002456397i64)?;
                            ops::i64_store(vm, 0, l98, 24u32, 7575109760129721156i64)?;
                            ops::i64_store(vm, 0, l98, 32u32, 8029953832709660782i64)?;
                            ops::i32_store8(vm, 0, l98, 40u32, 115i32)?;
                            ops::i32_store8(vm, 0, l98, 41u32, 116i32)?;
                            ops::i32_store8(vm, 0, l98, 42u32, 105i32)?;
                            ops::i32_store8(vm, 0, l98, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l98, 44u32, 103i32)?;
                            ops::i32_store8(vm, 0, l98, 45u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l98, host)?;
                            l99 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l100, 4u32, l95)?;
                            ops::i32_store(vm, 0, l100, 8u32, l97)?;
                            ops::i32_store(vm, 0, l100, 12u32, l99)?;
                            l101 = l100;
                            return Ok(l101);
                        } else {
                        }
                    }
                    l46 = ops::i64_add(l46, 1i64);
                } else {
                }
            }
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l102 = s_i32_0;
    l103 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l45, host)?;
    l104 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
    l106 = l105;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, l102)?;
    ops::i32_store8(vm, 0, l107, 4u32, l103)?;
    ops::i32_store(vm, 0, l107, 8u32, l104)?;
    ops::i32_store(vm, 0, l107, 12u32, l106)?;
    l108 = l107;
    return Ok(l108);
    }

    #[inline(never)]
    pub fn f_ebf0147ae0fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 64i64;
    l3 = l0;
    l4 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l6 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 2usize, l3, l4, l5, l2, l1, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l8 = l7;
                    return Ok(l8);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l10 = ops::i64_extend_i32_u(s_i32_0);
            'blk_4: {
                if ops::i64_eq(l10, 0i64) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, l9, host)?;
            'blk_5: {
                if ops::i64_lt_u(l10, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l11 = l9;
            l12 = ops::i64_sub(l10, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    l17 = 0i64;
                    l18 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l16)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                    l27 = s_i32_0;
                    l4 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                    l5 = s_i32_0;
                } else {
                    break 'blk_1;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = l3;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, l28)?;
    ops::i32_store8(vm, 0, l33, 4u32, l29)?;
    ops::i32_store(vm, 0, l33, 8u32, l30)?;
    ops::i32_store(vm, 0, l33, 12u32, l32)?;
    l34 = l33;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_2c4dd4deba78(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = ops::i32_eqz(s_i32_0);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_a633aa78ba0f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, 239i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, 191i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, 189i32, host)?;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                        l8 = s_i32_0;
                        l9 = 65533i32;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                            } else {
                                s_i32_0 = l9;
                            }
                        }
                        l10 = s_i32_0;
                        'blk_6: {
                            if ops::i32_le_u(l10, 127i32) != 0 {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                            } else {
                                'blk_7: {
                                    if ops::i32_le_u(l10, 2047i32) != 0 {
                                        s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 6i32, host)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(192i32, s_i32_2), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(l10, 63i32)), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                    } else {
                                        'blk_8: {
                                            if ops::i32_le_u(l10, 65535i32) != 0 {
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 12i32, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(224i32, s_i32_2), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 6i32, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(s_i32_2, 63i32)), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(l10, 63i32)), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                            } else {
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 18i32, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(240i32, s_i32_2), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 12i32, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(s_i32_2, 63i32)), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                                s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, 6i32, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(s_i32_2, 63i32)), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_or(128i32, ops::i32_and(l10, 63i32)), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_5c11e72c9404(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = ops::i32_and(l0, 255i32);
    'blk_1: {
        if ops::i32_le_u(l1, 255i32) != 0 {
            l2 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store8(vm, 0, l5, 1u32, l3)?;
            ops::i32_store8(vm, 0, l5, 2u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 1u32, l7)?;
            ops::i32_store8(vm, 0, l9, 2u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    l11 = 0i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 1u32)?;
        } else {
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_12070b02595d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    'blk_1: {
        if ops::i32_ge_u(l3, 32i32) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    l13 = 0i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
        } else {
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_ef50be3052ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, l4)?;
    ops::i32_store8(vm, 0, l9, 4u32, l5)?;
    ops::i32_store(vm, 0, l9, 8u32, l6)?;
    ops::i32_store8(vm, 0, l9, 12u32, l7)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = l9;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_bdfdb379f4f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_5: {
                                        if l2 != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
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
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_499785e7ae25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l4, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = ops::i64_add(l1, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 1114112i64;
                    l8 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    l10 = l9;
                    l11 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l12 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, l10)?;
                    ops::i32_store8(vm, 0, l13, 4u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = l13;
                    return Ok(l14);
                } else {
                }
            }
            l15 = 1114112i64;
            l16 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_2;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l6, l17, host)?;
            l18 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l18, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l19 = ops::i64_add(l1, 2i64);
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_6: {
                        if ops::i64_ge_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l22 = s_i32_0;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            l24 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            l25 = ops::i64_extend_i32_u(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store(vm, 0, l26, 0u32, l23)?;
                            ops::i32_store8(vm, 0, l26, 4u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            l27 = l26;
                            return Ok(l27);
                        } else {
                        }
                    }
                    l28 = 1114112i64;
                    l29 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_2;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l19, l30, host)?;
                    l31 = s_i32_0;
                    l32 = 1i32;
                    l33 = ops::i64_add(l19, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l34, 4u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    return Ok(l35);
                } else {
                }
            }
            l36 = l18;
            l37 = 1i32;
            l38 = ops::i64_add(l6, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l36)?;
            ops::i32_store8(vm, 0, l39, 4u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    l41 = l5;
    l42 = 0i32;
    l43 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, l41)?;
    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_55ae44798bb7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_and(l1, 63i64);
    l4 = l0;
    l5 = l3;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_5: {
                s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
                'blk_6: {
                    if ops::i64_eq(s_i64_0, l1) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l2, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l26 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                        ops::i32_store(vm, 0, l28, 4u32, l27)?;
                        l29 = l28;
                        return Ok(l29);
                    } else {
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l30 = 0i32;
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
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_7c382c975385(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_and(l1, 63i64);
    l5 = l0;
    l6 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        } else {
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
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l18, l17, host)?;
    l19 = l1;
    l20 = l2;
    l21 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l19)?;
    ops::i32_store(vm, 0, l22, 8u32, l20)?;
    ops::i32_store(vm, 0, l22, 12u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 64i64, host)?;
    l24 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l24, l0, host)?;
    l25 = l4;
    l26 = l23;
    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 7usize, l24, l25, l26, host)?;
            l27 = 1i32;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
            ops::i32_store8(vm, 0, l29, 1u32, l28)?;
            s_i32_0 = l29;
        } else {
            l30 = 0i32;
            l31 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l30)?;
            ops::i32_store8(vm, 0, l32, 1u32, l31)?;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 1u32)?;
            l34 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
    l35 = s_i32_0;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_6bc112fd1abb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l2, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l3, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            l6 = l0;
            l7 = 1i32;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 4u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l12, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l12, 18u32, 136i32)?;
            ops::i32_store8(vm, 0, l12, 19u32, 134i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l12, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l13 = l0;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 49i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l15, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l15, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l15, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l15, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l15, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l13)?;
                    ops::i32_store8(vm, 0, l17, 4u32, l14)?;
                    ops::i32_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l11, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l20 = l0;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 49i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l22, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l22, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l22, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l22, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l22, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l20)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l21)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l26, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l27 = l0;
                    l28 = 0i32;
                    l29 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    return Ok(l31);
                } else {
                }
            }
            l32 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l3, l2, l26, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l34 = s_i32_0;
            vm.memory_copy(0, 0, l34, l32, 20i32, host)?;
            ops::i32_store(vm, 0, l34, 0u32, l33)?;
            l35 = l34;
            l36 = l35;
            l37 = 1i32;
            l38 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l36)?;
            ops::i32_store8(vm, 0, l39, 4u32, l37)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            return Ok(l40);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_c322004ea546(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l35: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l3)?;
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
            ops::i32_store(vm, 0, l8, 0u32, l1)?;
            ops::i32_store8(vm, 0, l8, 4u32, l2)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l10 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l11 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l13, 16u32, l10)?;
    ops::i32_store(vm, 0, l13, 20u32, l11)?;
    ops::i32_store(vm, 0, l13, 24u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l14, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l16)?;
            ops::i32_store8(vm, 0, l21, 4u32, l17)?;
            ops::i32_store(vm, 0, l21, 8u32, l19)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l24 = 1114112i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l23, 0i64, l26, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l27 = s_i32_0;
            l28 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l27)?;
            ops::i32_store8(vm, 0, l33, 4u32, l28)?;
            ops::i32_store(vm, 0, l33, 8u32, l30)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_2;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l23, 0i64, l37, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l38 = s_i32_0;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 7886477448004968505i64)?;
            ops::i64_store(vm, 0, l42, 40u32, 8102931695414243937i64)?;
            ops::i32_store8(vm, 0, l42, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l42, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l42, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l42, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l38)?;
            ops::i32_store8(vm, 0, l44, 4u32, l39)?;
            ops::i32_store(vm, 0, l44, 8u32, l41)?;
            ops::i32_store(vm, 0, l44, 12u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l23, 1i64, l48, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l50 = s_i32_0;
    l51 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l52 = s_i32_0;
    vm.memory_copy(0, 0, l52, l50, 20i32, host)?;
    ops::i32_store8(vm, 0, l52, 4u32, l51)?;
    l53 = l52;
    l54 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l55 = s_i32_0;
    vm.memory_copy(0, 0, l55, l53, 20i32, host)?;
    ops::i32_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    l57 = l56;
    l58 = 1i32;
    l59 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l60, 16u32, l59)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l57)?;
    ops::i32_store8(vm, 0, l64, 4u32, l58)?;
    ops::i32_store(vm, 0, l64, 8u32, l61)?;
    ops::i32_store(vm, 0, l64, 12u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_0d972a01a64d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 5i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            l6 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l10, 0i64, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l14 = s_i32_0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l14)?;
            ops::i32_store8(vm, 0, l18, 4u32, l15)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l10, 0i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l20, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l21 = s_i32_0;
            l22 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 52i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l23, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l23, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l23, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l23, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l21)?;
            ops::i32_store8(vm, 0, l25, 4u32, l22)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l27 = s_i32_0;
    l28 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l27)?;
    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_832c961a23b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l8, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l8, l9), host)?;
    l10 = s_i32_0;
    l11 = l0;
    l12 = 0i32;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l19 = s_i32_0;
    l20 = 0i32;
    l21 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l8)) != 0 {
                break 'blk_3;
            }
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l21, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
            l26 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l26, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l27 = ops::i64_add(l21, 1i64);
                    'blk_7: {
                        if ops::i64_lt_u(l27, l8) != 0 {
                            l28 = 1114112i64;
                            l29 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l30 = s_i32_2;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l27, l30, host)?;
                            l31 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l31, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l31, host)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l27, 1i64);
                        } else {
                            l19 = l26;
                            l20 = 1i32;
                            l21 = l27;
                        }
                    }
                    'blk_8: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_9: {
                if l12 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_10: {
                        if l14 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l17;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    'blk_12: {
                        if l12 != 0 {
                            s_i32_0 = l13;
                        } else {
                            'blk_13: {
                                if l14 != 0 {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                }
                            }
                        }
                    }
                    l32 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l26, l32) != 0 {
                            l12 = 0i32;
                            l14 = 0i32;
                            l15 = 0i32;
                            l16 = 0i32;
                            l17 = 0i32;
                            l18 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                            l19 = l26;
                            l20 = 1i32;
                            l21 = ops::i64_add(l21, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_15: {
                        if ops::i32_eqz(l17) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_16: {
                                if ops::i32_eqz(l20) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                    'blk_17: {
                                        if ops::i32_ne(l19, s_i32_1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_ne(l19, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l33 = s_i32_0;
                    'blk_18: {
                        if l12 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_19: {
                                if l14 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l18);
                                }
                            }
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_21: {
                                if ops::i32_eq(l26, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l33;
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
                    l34 = s_i32_0;
                    'blk_23: {
                        if l34 != 0 {
                            'blk_24: {
                                if l14 != 0 {
                                    'blk_25: {
                                        if ops::i32_eqz(l15) != 0 {
                                            s_i32_0 = ops::i32_eqz(l16);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l35 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l11, l25, l2, l32, l35, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                            l11 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l37 = l36;
                                    return Ok(l37);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l36, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                    'blk_28: {
                                        if l14 != 0 {
                                            l16 = 1i32;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                    l19 = s_i32_0;
                                    l20 = 1i32;
                                    l21 = ops::i64_add(l21, 1i64);
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    'blk_29: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_30: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l26, s_i32_1);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l13 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_32: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l26, s_i32_1);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l12 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l13 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_34: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l14 = 1i32;
                    l15 = 0i32;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l1, l21, l8, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l39 = l1;
                            l40 = ops::i64_add(l21, 1i64);
                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                            l41 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l40, l41) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l41, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l42 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l39, l40, l41, host)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                    s_i32_0 = l44;
                                } else {
                                    l45 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store8(vm, 0, l48, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                    s_i32_0 = l48;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                    l50 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l50, host)?;
                                } else {
                                }
                            }
                            l15 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                            l21 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_39: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    l51 = 1114112i64;
                    l52 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_2;
                    ops::i64_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 1i64), l53, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l54 = s_i32_0;
                    l55 = 1114112i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 2i64), l57, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l58 = s_i32_0;
                    l59 = 1114112i64;
                    l60 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_2;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 3i64), l61, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l62 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    'blk_40: {
                        if ops::i32_eq(l54, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l58, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l17 = 1i32;
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            'blk_42: {
                                if ops::i32_eq(l54, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                    'blk_43: {
                                        if ops::i32_eq(l54, s_i32_1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                            'blk_44: {
                                                if ops::i32_eq(l58, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                                    'blk_45: {
                                                        if ops::i32_eq(l58, s_i32_1) != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l62, s_i32_1);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                }
                            }
                            l18 = s_i32_0;
                            'blk_46: {
                                if ops::i32_eqz(l18) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l54, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l1, l21, l8, host)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            l64 = l1;
                                            l65 = ops::i64_add(l21, 1i64);
                                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                                            l66 = s_i64_0;
                                            'blk_49: {
                                                if ops::i64_le_u(l65, l66) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                    s_i32_0 = ops::i64_le_u(l66, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l67 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l64, l65, l66, host)?;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l69 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                                    s_i32_0 = l69;
                                                } else {
                                                    l70 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l71 = s_i32_0;
                                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                    l72 = l71;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l73 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l73, 0u32, l70)?;
                                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                                    s_i32_0 = l73;
                                                }
                                            }
                                            l74 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                                    l75 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l75, host)?;
                                                } else {
                                                }
                                            }
                                            s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l19 = s_i32_0;
                                            l20 = 1i32;
                                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                                            l21 = s_i64_0;
                                            continue 'blk_4;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_52: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l11, l25, l2, l20, l19, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l76, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            l77 = l76;
                            return Ok(l77);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l76, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l21, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
            l19 = l26;
            l20 = 1i32;
            l21 = ops::i64_add(l21, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l78 = l11;
    l79 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l10, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, l78)?;
    ops::i32_store8(vm, 0, l81, 4u32, l79)?;
    ops::i32_store(vm, 0, l81, 8u32, l80)?;
    l82 = l81;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_348f4f239ee8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            l3 = 1i32;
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
            ops::i32_store(vm, 0, l8, 0u32, l2)?;
            ops::i32_store8(vm, 0, l8, 4u32, l3)?;
            ops::i32_store(vm, 0, l8, 8u32, l5)?;
            ops::i32_store(vm, 0, l8, 12u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l10 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l20 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l20, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, 0i64, l23, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l24 = 1114112i64;
                    l25 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l26 = s_i32_2;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, ops::i64_sub(l20, 1i64), l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l27 = s_i32_0;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l31, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l31, 32u32, 8318823020889251897i64)?;
            ops::i64_store(vm, 0, l31, 40u32, 7791338837391581285i64)?;
            ops::i32_store8(vm, 0, l31, 48u32, 111i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l31, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l31, 50u32, 107i32)?;
            ops::i32_store8(vm, 0, l31, 51u32, 117i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 7957702707512483952i64)?;
            ops::i32_store8(vm, 0, l32, 24u32, 115i32)?;
            ops::i32_store8(vm, 0, l32, 25u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l31, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l27)?;
            ops::i32_store8(vm, 0, l34, 4u32, l28)?;
            ops::i32_store(vm, 0, l34, 8u32, l30)?;
            ops::i32_store(vm, 0, l34, 12u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_sub(l20, 2i64), host)?;
    l36 = s_i32_0;
    l37 = 1i64;
    l38 = ops::i64_sub(l20, 1i64);
    l39 = 1i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, l38)) != 0 {
                break 'blk_6;
            }
            l40 = 1114112i64;
            l41 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l42 = s_i32_2;
            ops::i64_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l19, l37, l42, host)?;
            l43 = s_i32_0;
            'blk_8: {
                if l39 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l43, s_i32_1, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l44 = s_i32_0;
                            l45 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            l47 = l46;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l48, 16u32, 8386658464824651349i64)?;
                            ops::i64_store(vm, 0, l48, 24u32, 3545212942387536997i64)?;
                            ops::i32_store8(vm, 0, l48, 32u32, 50i32)?;
                            ops::i32_store8(vm, 0, l48, 33u32, 32i32)?;
                            ops::i32_store8(vm, 0, l48, 34u32, 105i32)?;
                            ops::i32_store8(vm, 0, l48, 35u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l49 = s_i32_1;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l49, 16u32, 7310312400256070176i64)?;
                            ops::i32_store8(vm, 0, l49, 24u32, 32i32)?;
                            ops::i32_store8(vm, 0, l49, 25u32, 110i32)?;
                            ops::i32_store8(vm, 0, l49, 26u32, 111i32)?;
                            ops::i32_store8(vm, 0, l49, 27u32, 100i32)?;
                            ops::i32_store8(vm, 0, l49, 28u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l48, l49, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l50 = s_i32_1;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l50, 16u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l50, 24u32, 108i32)?;
                            ops::i32_store8(vm, 0, l50, 25u32, 105i32)?;
                            ops::i32_store8(vm, 0, l50, 26u32, 115i32)?;
                            ops::i32_store8(vm, 0, l50, 27u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l50, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, l44)?;
                            ops::i32_store8(vm, 0, l52, 4u32, l45)?;
                            ops::i32_store(vm, 0, l52, 8u32, l47)?;
                            ops::i32_store(vm, 0, l52, 12u32, l51)?;
                            l53 = l52;
                            return Ok(l53);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l43, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l36, s_i32_1, host)?;
                    l39 = 0i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l43, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l54 = s_i32_0;
                            l55 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l58, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l58, 24u32, 2319970853705696288i64)?;
                            ops::i32_store8(vm, 0, l58, 32u32, 115i32)?;
                            ops::i32_store8(vm, 0, l58, 33u32, 101i32)?;
                            ops::i32_store8(vm, 0, l58, 34u32, 112i32)?;
                            ops::i32_store8(vm, 0, l58, 35u32, 97i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l59 = s_i32_1;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l59, 16u32, 7955925892594950514i64)?;
                            ops::i32_store8(vm, 0, l59, 24u32, 32i32)?;
                            ops::i32_store8(vm, 0, l59, 25u32, 114i32)?;
                            ops::i32_store8(vm, 0, l59, 26u32, 101i32)?;
                            ops::i32_store8(vm, 0, l59, 27u32, 118i32)?;
                            ops::i32_store8(vm, 0, l59, 28u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l58, l59, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l60 = s_i32_1;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 20i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 20i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l60, 16u32, 7306087014282392434i64)?;
                            ops::i64_store(vm, 0, l60, 24u32, 2337497310896811040i64)?;
                            ops::i32_store8(vm, 0, l60, 32u32, 108i32)?;
                            ops::i32_store8(vm, 0, l60, 33u32, 105i32)?;
                            ops::i32_store8(vm, 0, l60, 34u32, 115i32)?;
                            ops::i32_store8(vm, 0, l60, 35u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l60, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l61 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, l54)?;
                            ops::i32_store8(vm, 0, l62, 4u32, l55)?;
                            ops::i32_store(vm, 0, l62, 8u32, l57)?;
                            ops::i32_store(vm, 0, l62, 12u32, l61)?;
                            l63 = l62;
                            return Ok(l63);
                        } else {
                        }
                    }
                    l39 = 1i32;
                }
            }
            l37 = ops::i64_add(l37, 1i64);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l64 = s_i32_0;
    l65 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l36, host)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i32_store(vm, 0, l69, 0u32, l64)?;
    ops::i32_store8(vm, 0, l69, 4u32, l65)?;
    ops::i32_store(vm, 0, l69, 8u32, l66)?;
    ops::i32_store(vm, 0, l69, 12u32, l68)?;
    vm.deduct_1(host)?;
    l70 = l69;
    return Ok(l70);
    }

    #[inline(never)]
    pub fn f_6ba0432cd7cf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l7, s_i32_1, host)?;
    s_i32_0 = l7;
    'blk_1: {
        if l1 != 0 {
            s_i32_1 = l2;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l3 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l8, l4, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l7, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if l5 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l9, l6, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l7, s_i32_1, host)?;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l19 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        if ops::i64_lt_u(l19, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = 1114112i64;
            l21 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_2;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, 0i64, l22, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = 1114112i64;
                    l24 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_2;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, ops::i64_sub(l19, 1i64), l25, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l26 = s_i32_0;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 55i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l30, 32u32, 7308339893509562425i64)?;
            ops::i64_store(vm, 0, l30, 40u32, 8223706451813953824i64)?;
            ops::i32_store8(vm, 0, l30, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 49u32, 115i32)?;
            ops::i32_store8(vm, 0, l30, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l30, 51u32, 111i32)?;
            ops::i32_store8(vm, 0, l30, 52u32, 110i32)?;
            ops::i32_store8(vm, 0, l30, 53u32, 115i32)?;
            ops::i32_store8(vm, 0, l30, 54u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l26)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l32, 4u32, l27)?;
            ops::i32_store(vm, 0, l32, 8u32, l29)?;
            ops::i32_store(vm, 0, l32, 12u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l34 = s_i32_0;
    l35 = 1i64;
    l36 = ops::i64_sub(l19, 1i64);
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l35, l36)) != 0 {
                break 'blk_8;
            }
            l37 = 1114112i64;
            l38 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_2;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, l35, l39, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l40 = s_i32_0;
                    l41 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 43i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 7575166089654006388i64)?;
                    ops::i32_store8(vm, 0, l44, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l44, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l44, 42u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l40)?;
                    ops::i32_store8(vm, 0, l46, 4u32, l41)?;
                    ops::i32_store(vm, 0, l46, 8u32, l43)?;
                    ops::i32_store(vm, 0, l46, 12u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
            l35 = ops::i64_add(l35, 1i64);
            'blk_11: {
                if ops::i64_ge_u(ops::i64_add(l35, 2i64), l36) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l48 = s_i32_0;
                    l49 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7310575174812004948i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 3977019458677121124i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 2334391211922715680i64)?;
                    ops::i32_store8(vm, 0, l52, 40u32, 105i32)?;
                    ops::i32_store8(vm, 0, l52, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l52, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l52, 43u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l52, host)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l49)?;
                    ops::i32_store(vm, 0, l54, 8u32, l51)?;
                    ops::i32_store(vm, 0, l54, 12u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, l35, l58, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l59 = s_i32_0;
            l60 = 1114112i64;
            l61 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l62 = s_i32_2;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, ops::i64_add(l35, 1i64), l62, host)?;
            l63 = s_i32_0;
            l35 = ops::i64_add(l35, 2i64);
            'blk_12: {
                if ops::i64_ge_u(l35, l36) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l64 = s_i32_0;
                    l65 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l66 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 48i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l68, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l68, 24u32, 8295742030033285748i64)?;
                    ops::i64_store(vm, 0, l68, 32u32, 7575182543489229429i64)?;
                    ops::i64_store(vm, 0, l68, 40u32, 3691035384780955758i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 26i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 7957702707512483897i64)?;
                    ops::i32_store8(vm, 0, l69, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l69, 25u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l68, l69, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l64)?;
                    ops::i32_store8(vm, 0, l71, 4u32, l65)?;
                    ops::i32_store(vm, 0, l71, 8u32, l67)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l18, l35, host)?;
            l73 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l73, 8u32)?;
            l35 = s_i64_0;
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_ge_u(l35, l36) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l74 = s_i32_0;
                    l75 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 48i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l78, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l78, 24u32, 8007511653881574004i64)?;
                    ops::i64_store(vm, 0, l78, 32u32, 7955925900982577762i64)?;
                    ops::i64_store(vm, 0, l78, 40u32, 4121700967133692960i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 8317708090562933280i64)?;
                    ops::i32_store8(vm, 0, l79, 24u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l78, l79, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, l74)?;
                    ops::i32_store8(vm, 0, l81, 4u32, l75)?;
                    ops::i32_store(vm, 0, l81, 8u32, l77)?;
                    ops::i32_store(vm, 0, l81, 12u32, l80)?;
                    l82 = l81;
                    return Ok(l82);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l18, l35, host)?;
            l83 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l83, 8u32)?;
            l35 = s_i64_0;
            'blk_14: {
                if ops::i64_ge_u(l35, l36) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l84 = 1114112i64;
                    l85 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l86 = s_i32_2;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, l35, l86, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l87 = s_i32_0;
                    l88 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    l90 = l89;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 50i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l91, 24u32, 7142770793022251844i64)?;
                    ops::i64_store(vm, 0, l91, 32u32, 8367801831567617900i64)?;
                    ops::i64_store(vm, 0, l91, 40u32, 8388271400937351538i64)?;
                    ops::i32_store8(vm, 0, l91, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l91, 49u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l91, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l87)?;
                    ops::i32_store8(vm, 0, l93, 4u32, l88)?;
                    ops::i32_store(vm, 0, l93, 8u32, l90)?;
                    ops::i32_store(vm, 0, l93, 12u32, l92)?;
                    l94 = l93;
                    return Ok(l94);
                } else {
                }
            }
            l35 = ops::i64_add(l35, 1i64);
            l95 = l59;
            l96 = l63;
            s_i32_1 = ops::i32_load(vm, 0, l73, 0u32)?;
            l97 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l83, 0u32)?;
            l98 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, l95)?;
            ops::i32_store(vm, 0, l99, 4u32, l96)?;
            ops::i32_store(vm, 0, l99, 8u32, l97)?;
            ops::i32_store(vm, 0, l99, 12u32, l98)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l34, l99, host)?;
            'blk_16: {
                if ops::i64_lt_u(l35, l36) != 0 {
                    l100 = 1114112i64;
                    vm.deduct_1(host)?;
                    l101 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_2;
                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l18, l35, l102, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            l103 = s_i32_0;
                            l104 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            l106 = l105;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                            ops::i32_store(vm, 0, l107, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l107, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l107, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l107, 24u32, 2319970853705696288i64)?;
                            ops::i64_store(vm, 0, l107, 32u32, 2336916743122085218i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l108 = s_i32_1;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 12i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 12i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l108, 16u32, 7575166089654006388i64)?;
                            ops::i32_store8(vm, 0, l108, 24u32, 116i32)?;
                            ops::i32_store8(vm, 0, l108, 25u32, 101i32)?;
                            ops::i32_store8(vm, 0, l108, 26u32, 109i32)?;
                            ops::i32_store8(vm, 0, l108, 27u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l107, l108, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l109 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, l103)?;
                            ops::i32_store8(vm, 0, l110, 4u32, l104)?;
                            ops::i32_store(vm, 0, l110, 8u32, l106)?;
                            ops::i32_store(vm, 0, l110, 12u32, l109)?;
                            l111 = l110;
                            return Ok(l111);
                        } else {
                        }
                    }
                    l35 = ops::i64_add(l35, 1i64);
                } else {
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l112 = s_i32_0;
    l113 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l34, host)?;
    l114 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
    l116 = l115;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l117 = s_i32_0;
    ops::i32_store(vm, 0, l117, 0u32, l112)?;
    ops::i32_store8(vm, 0, l117, 4u32, l113)?;
    ops::i32_store(vm, 0, l117, 8u32, l114)?;
    ops::i32_store(vm, 0, l117, 12u32, l116)?;
    l118 = l117;
    return Ok(l118);
    }

    #[inline(never)]
    pub fn f_3b8f06cfe4fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_6;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l6 = s_i32_0;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store8(vm, 0, l10, 5u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l12 = s_i32_0;
    l13 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l14 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, l12)?;
    ops::i32_store8(vm, 0, l17, 4u32, l13)?;
    ops::i32_store8(vm, 0, l17, 5u32, l14)?;
    ops::i32_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_991075b9937e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, l1, 1i32, l2, 1i32, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l11 = s_i32_0;
    l12 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l13 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, l11)?;
    ops::i32_store8(vm, 0, l16, 4u32, l12)?;
    ops::i32_store8(vm, 0, l16, 5u32, l13)?;
    ops::i32_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_b92acb3dceb9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, 1i32, s_i32_2, 1i32, l1, 1i32, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l4;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l15 = s_i32_0;
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l16, l15) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
            l17 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l18 = s_i32_0;
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l18, host)?;
                l19 = 1114112i64;
                l20 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l21 = s_i32_6;
                ops::i64_store(vm, 0, l21, 0u32, l19)?;
                ops::i64_store(vm, 0, l21, 8u32, l20)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l4, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l21, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l23 = l4;
                        l24 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l25 = s_i32_0;
                        ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                        ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                        l26 = l25;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store(vm, 0, l28, 0u32, l23)?;
                        ops::i32_store8(vm, 0, l28, 4u32, l24)?;
                        ops::i32_store(vm, 0, l28, 8u32, l26)?;
                        ops::i32_store(vm, 0, l28, 12u32, l27)?;
                        l29 = l28;
                        return Ok(l29);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_8: {
                            l35 = l18;
                            s_i32_1 = ops::i32_load(vm, 0, l34, 12u32)?;
                            l36 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l37 = s_i32_1;
                            ops::i32_store(vm, 0, l37, 0u32, l35)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l37, host)?;
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l38 = l4;
    l39 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    l40 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, l38)?;
    ops::i32_store8(vm, 0, l43, 4u32, l39)?;
    ops::i32_store(vm, 0, l43, 8u32, l40)?;
    ops::i32_store(vm, 0, l43, 12u32, l42)?;
    l44 = l43;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_612c7c601260_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = l5;
                    l7 = 0i32;
                    l8 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, l6)?;
                    ops::i32_store8(vm, 0, l10, 4u32, l7)?;
                    ops::i32_store8(vm, 0, l10, 5u32, l8)?;
                    ops::i32_store(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 1i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_4: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l14, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                                    l15 = 1114112i64;
                                    l16 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l17 = s_i32_2;
                                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i64, l17, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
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
            'blk_6: {
                if s_i32_0 != 0 {
                    'blk_7: {
                        if l3 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                            l18 = 1114112i64;
                            l19 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l20 = s_i32_2;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i64, l20, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l2, host)?;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l21 = s_i32_0;
                    'blk_8: {
                        if l21 != 0 {
                            l22 = l5;
                            l23 = 1i32;
                            l24 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            l26 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, l22)?;
                            ops::i32_store8(vm, 0, l27, 4u32, l23)?;
                            ops::i32_store8(vm, 0, l27, 5u32, l24)?;
                            ops::i32_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l28));
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_9: {
                if l3 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
                    let __t0 = l5;
                    let __t1 = s_i32_1;
                    let __t2 = s_i32_2;
                    let __t3 = l2;
                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l31 = s_i32_6;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l33 = l5;
                    l34 = 0i32;
                    l35 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l33)?;
                    ops::i32_store8(vm, 0, l37, 4u32, l34)?;
                    ops::i32_store8(vm, 0, l37, 5u32, l35)?;
                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
                } else {
                }
            }
            l39 = l5;
            l40 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l41 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l39)?;
            ops::i32_store8(vm, 0, l44, 4u32, l40)?;
            ops::i32_store8(vm, 0, l44, 5u32, l41)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
        } else {
        }
    }
    'blk_11: {
        if l3 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            let __t4 = l0;
            let __t5 = s_i32_1;
            let __t6 = s_i32_2;
            let __t7 = l2;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l48 = s_i32_6;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l0, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l50 = s_i32_0;
            l51 = 0i32;
            l52 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l50)?;
            ops::i32_store8(vm, 0, l54, 4u32, l51)?;
            ops::i32_store8(vm, 0, l54, 5u32, l52)?;
            ops::i32_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
    l56 = s_i32_0;
    l57 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l58 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, l56)?;
    ops::i32_store8(vm, 0, l61, 4u32, l57)?;
    ops::i32_store8(vm, 0, l61, 5u32, l58)?;
    ops::i32_store(vm, 0, l61, 8u32, l60)?;
    l62 = l61;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
    }

    #[inline(never)]
    pub fn f_612c7c601260(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_612c7c601260_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0f40f7ed4a49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store8(vm, 0, l8, 5u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l11 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l13)?;
    l12 = l14;
    l15 = 0i64;
    l16 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            l17 = l15;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l11, l17, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                } else {
                    l21 = 0i32;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l21)?;
                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                    s_i32_0 = l26;
                }
            }
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = l28;
                } else {
                    l29 = 0i64;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            l15 = ops::i64_add(l15, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l16, l33, 1i32, l10, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 5u32)?;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l36 = l35;
                    return Ok(l36);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
            l39 = s_i32_0;
            l40 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l40, l39) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
                    l41 = s_i32_0;
                    'blk_10: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l41, host)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, l41, host)?;
                                l12 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l41, host)?;
                            } else {
                            }
                        }
                    }
                    l40 = ops::i32_add(l40, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l16, l33, 1i32, l10, host)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 5u32)?;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l44 = l43;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l47 = s_i32_0;
            l48 = 0i32;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l48, l47) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                    l49 = s_i32_0;
                    'blk_16: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l49, host)?;
                        'blk_17: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, l49, host)?;
                                l12 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l49, host)?;
                            } else {
                            }
                        }
                    }
                    l48 = ops::i32_add(l48, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l16, l32, l33, 1i32, l10, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 5u32)?;
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l55 = s_i32_0;
            l56 = 0i32;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l56, l55) != 0 {
                        break 'blk_20;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l54, ops::i32_mul(l56, 4i32)), 0u32)?;
                    l57 = s_i32_0;
                    'blk_22: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l57, host)?;
                        'blk_23: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, l57, host)?;
                                l12 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l57, host)?;
                            } else {
                            }
                        }
                    }
                    l56 = ops::i32_add(l56, 1i32);
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l58 = l16;
    l59 = 1i32;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, l58)?;
    ops::i32_store8(vm, 0, l63, 4u32, l59)?;
    ops::i32_store8(vm, 0, l63, 5u32, l60)?;
    ops::i32_store(vm, 0, l63, 8u32, l62)?;
    l64 = l63;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_5ce2792a1f1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l18: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l3, host)?;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l4 = l6;
    l7 = 0i64;
    l8 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            l9 = l7;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l2, l9, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 0i32;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                }
            }
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                    l20 = s_i32_0;
                    s_i32_0 = l20;
                } else {
                    l21 = 0i64;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = l23;
                }
            }
            l24 = s_i32_0;
            l7 = ops::i64_add(l7, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
            l25 = s_i32_0;
            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l8, l25, 0i32, s_i32_3, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l28 = l8;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l29)?;
                    ops::i32_store(vm, 0, l33, 8u32, l31)?;
                    ops::i32_store(vm, 0, l33, 12u32, l32)?;
                    l34 = l33;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l37 = s_i32_0;
            l38 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l38, l37) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
                    l39 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l39, host)?;
                        'blk_9: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l39, host)?;
                                l4 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l39, host)?;
                            } else {
                            }
                        }
                    }
                    l38 = ops::i32_add(l38, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l8, l25, 0i32, s_i32_3, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l42 = l8;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l46 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l47, 4u32, l43)?;
                    ops::i32_store(vm, 0, l47, 8u32, l45)?;
                    ops::i32_store(vm, 0, l47, 12u32, l46)?;
                    l48 = l47;
                    return Ok(l48);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
            l51 = s_i32_0;
            l52 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l52, l51) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l50, ops::i32_mul(l52, 4i32)), 0u32)?;
                    l53 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l53, host)?;
                        'blk_14: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l53, host)?;
                                l4 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l53, host)?;
                            } else {
                            }
                        }
                    }
                    l52 = ops::i32_add(l52, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_4 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l8, l24, l25, 0i32, s_i32_4, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = l8;
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                    vm.deduct_1(host)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l56)?;
                    ops::i32_store8(vm, 0, l61, 4u32, l57)?;
                    ops::i32_store(vm, 0, l61, 8u32, l59)?;
                    ops::i32_store(vm, 0, l61, 12u32, l60)?;
                    l62 = l61;
                    return Ok(l62);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            l63 = s_i32_0;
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, l67, host)?;
                        'blk_19: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l67, host)?;
                                l4 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l67, host)?;
                            } else {
                            }
                        }
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l68 = l8;
    l69 = 1i32;
    l70 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, l68)?;
    ops::i32_store8(vm, 0, l73, 4u32, l69)?;
    ops::i32_store(vm, 0, l73, 8u32, l70)?;
    ops::i32_store(vm, 0, l73, 12u32, l72)?;
    l74 = l73;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_449026915b15(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l5)?;
    ops::i32_store(vm, 0, l7, 24u32, l6)?;
    l8 = l7;
    l9 = l8;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l13, host)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l15 = l3;
                        l16 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 12u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l18 = s_i32_0;
                        ops::i32_store(vm, 0, l18, 0u32, l15)?;
                        ops::i32_store8(vm, 0, l18, 4u32, l16)?;
                        ops::i32_store(vm, 0, l18, 8u32, l17)?;
                        l19 = l18;
                        return Ok(l19);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                l22 = s_i32_0;
                l23 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l23, l22) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                        l24 = s_i32_0;
                        'blk_7: {
                            s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l26 = l3;
                                    l27 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l26)?;
                                    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 5u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l31 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l31, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l31, host)?;
                                            l32 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                            l3 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l33 = l32;
                                                    return Ok(l33);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    'blk_13: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_7;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_1 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                    l34 = l31;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l35 = s_i32_2;
                                                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                                    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l35, 16u32, l34)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l35, host)?;
                                                    l36 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l37 = l36;
                                                            return Ok(l37);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l38 = l3;
                                                            l39 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                                            l40 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l41 = s_i32_0;
                                                            ops::i32_store(vm, 0, l41, 0u32, l38)?;
                                                            ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                                                            ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                                            l42 = l41;
                                                            return Ok(l42);
                                                        } else {
                                                        }
                                                    }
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
                        l23 = ops::i32_add(l23, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l43, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l43, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    'blk_21: {
                        if l2 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l44, 8u32)?;
                            l46 = l43;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l47 = s_i32_2;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l47, 16u32, l46)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l47, host)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l49 = l48;
                                    return Ok(l49);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    l50 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
                                    'blk_25: {
                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            l51 = 1114112i64;
                                            l52 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l53 = s_i32_2;
                                            ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                            ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l50, 0i64, l53, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l54 = l3;
                                            l55 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                                            l56 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l57 = s_i32_0;
                                            ops::i32_store(vm, 0, l57, 0u32, l54)?;
                                            ops::i32_store8(vm, 0, l57, 4u32, l55)?;
                                            ops::i32_store(vm, 0, l57, 8u32, l56)?;
                                            l58 = l57;
                                            return Ok(l58);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l59 = l3;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    l62 = l61;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, l59)?;
    ops::i32_store8(vm, 0, l63, 4u32, l60)?;
    ops::i32_store(vm, 0, l63, 8u32, l62)?;
    l64 = l63;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_85ed755433d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l4)?;
            ops::i32_store8(vm, 0, l11, 4u32, l5)?;
            ops::i32_store8(vm, 0, l11, 5u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
    l13 = s_i32_0;
    l14 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l15 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l16 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l18, 16u32, l15)?;
    ops::i32_store(vm, 0, l18, 20u32, l16)?;
    ops::i32_store(vm, 0, l18, 24u32, l17)?;
    l19 = l18;
    l20 = l19;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l14, l1, l24, host)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l26 = l14;
                        l27 = 2i32;
                        l28 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l29 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                        ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                        l31 = l30;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l32 = s_i32_0;
                        ops::i32_store(vm, 0, l32, 0u32, l26)?;
                        ops::i32_store8(vm, 0, l32, 4u32, l27)?;
                        ops::i32_store8(vm, 0, l32, 5u32, l28)?;
                        ops::i32_store(vm, 0, l32, 8u32, l29)?;
                        ops::i32_store(vm, 0, l32, 12u32, l31)?;
                        l33 = l32;
                        return Ok(l33);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                l34 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                l36 = s_i32_0;
                l37 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l37, l36) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                        l38 = s_i32_0;
                        'blk_8: {
                            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, s_i32_1, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l40 = l14;
                                    l41 = 2i32;
                                    l42 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                    l45 = l44;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, l40)?;
                                    ops::i32_store8(vm, 0, l46, 4u32, l41)?;
                                    ops::i32_store8(vm, 0, l46, 5u32, l42)?;
                                    ops::i32_store(vm, 0, l46, 8u32, l43)?;
                                    ops::i32_store(vm, 0, l46, 12u32, l45)?;
                                    l47 = l46;
                                    return Ok(l47);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 5u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                            l48 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l48, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, l48, l13, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_85ed755433d7(vm, dispatch, g_map, c_map, l14, s_i32_1, l13, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l50 = l49;
                                    return Ok(l50);
                                } else {
                                }
                            }
                        }
                        l37 = ops::i32_add(l37, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l51 = l14;
    l52 = 0i32;
    l53 = 0i32;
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
    ops::i32_store8(vm, 0, l58, 4u32, l52)?;
    ops::i32_store8(vm, 0, l58, 5u32, l53)?;
    ops::i32_store(vm, 0, l58, 8u32, l55)?;
    ops::i32_store(vm, 0, l58, 12u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_c16f79ef7d64_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_2;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_c16f79ef7d64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c16f79ef7d64_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8508f495a593(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l3, 2i64) != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_2;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l3, 1i64), l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 1i64;
            l13 = ops::i64_sub(l3, 1i64);
            'blk_5: {
                if ops::i64_le_u(l12, l13) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l13, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l11, l12, l13, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = l22;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_bf024d5112c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                break 'blk_1;
            }
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            l14 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l14, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l14, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l15 = ops::i64_add(l9, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l15, l8) != 0 {
                            l16 = 1114112i64;
                            l17 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_3;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l15, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l15, 1i64);
                        } else {
                            l9 = l15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l14, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l14, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l14, s_i32_1) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                        }
                    }
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_9;
                            }
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_2;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l22, host)?;
                            l23 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l23, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, l19) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_eq(l14, s_i32_1) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_13;
                            }
                            l24 = 1114112i64;
                            l25 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l26 = s_i32_2;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l26, host)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                            l28 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_15: {
                                if ops::i32_eq(l28, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l28, s_i32_1);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                                    l29 = ops::i64_add(l9, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l29, l8) != 0 {
                                            l30 = 1114112i64;
                                            l31 = 0i64;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l32 = s_i32_3;
                                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l29, l32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l29, 1i64);
                                        } else {
                                            l9 = l29;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_18: {
                                if ops::i32_eq(l28, s_i32_1) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            'blk_19: {
                if ops::i32_ne(l14, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l34 = l5;
                                    l35 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, l34)?;
                                    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                    l38 = l37;
                                    return Ok(l38);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_23: {
                        if ops::i32_eq(l14, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l14, s_i32_1);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_25: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l14, s_i32_1);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i64_gt_u(l6, 0i64);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l13, host)?;
            l39 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            'blk_28: {
                if ops::i32_ne(l39, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l39, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l41 = l5;
                                    l42 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, l41)?;
                                    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                                    l45 = l44;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    vm.deduct_1(host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l46, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l5, l13, l46, l6, l3, l4, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l48 = l47;
                            return Ok(l48);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l47, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l46, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l46, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            vm.deduct_1(host)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, l46, l6, l3, l4, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            l50 = l5;
                            l51 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l53, 4u32, l51)?;
                            ops::i32_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            return Ok(l54);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l49, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l55 = l5;
    l56 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, l55)?;
    ops::i32_store8(vm, 0, l58, 4u32, l56)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_d3f25ae6c9ba_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l0;
            l3 = 1i32;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l2)?;
            ops::i32_store8(vm, 0, l5, 4u32, l3)?;
            ops::i32_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_3;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_4;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = 0i64;
    let __t3 = l7;
    let __t4 = l8;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_d3f25ae6c9ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d3f25ae6c9ba_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a71492e901e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_a71492e901e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a71492e901e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_597424b3b38b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l7, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_add(l2, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l8, l1) != 0 {
                            s_i64_0 = ops::i64_add(l8, 1i64);
                        } else {
                            s_i64_0 = l8;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_7;
                            }
                            l9 = 1114112i64;
                            l10 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l11 = s_i32_2;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l12 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l12, s_i32_1) != 0 {
                                    break 'blk_7;
                                } else {
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_11;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_13: {
                                if ops::i32_eq(l16, s_i32_1) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_15;
                            }
                            l17 = 1114112i64;
                            l18 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_2;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l19, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l20 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_17: {
                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l20, s_i32_1);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l21 = ops::i64_add(l2, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l21, l1) != 0 {
                                            s_i64_0 = ops::i64_add(l21, 1i64);
                                        } else {
                                            s_i64_0 = l21;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_20: {
                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                    break 'blk_15;
                                } else {
                                }
                            }
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            'blk_21: {
                if ops::i32_ne(l7, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l22 = 1i32;
                            return Ok(l22);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            'blk_23: {
                if ops::i32_ne(l23, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l24 = 1i32;
                            return Ok(l24);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l25, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    return Ok(l27);
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = 0i32;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_b322c7d3ae59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 6i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l0, s_i32_1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l5 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 188i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l6, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l7)?;
            ops::i32_store8(vm, 0, l13, 4u32, l8)?;
            ops::i32_store(vm, 0, l13, 8u32, l10)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l15, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l15, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l15, 19u32, 134i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l15, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l16 = l0;
            l17 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 46i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7954874407375302472i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 3539938451365586281i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 7306087014279492409i64)?;
            ops::i32_store8(vm, 0, l20, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l20, 41u32, 113i32)?;
            ops::i32_store8(vm, 0, l20, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l20, 43u32, 101i32)?;
            ops::i32_store8(vm, 0, l20, 44u32, 114i32)?;
            ops::i32_store8(vm, 0, l20, 45u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l16)?;
            ops::i32_store8(vm, 0, l22, 4u32, l17)?;
            ops::i32_store(vm, 0, l22, 8u32, l19)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l22, 12u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_6: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l24 = l5;
            l25 = 0i64;
            l26 = 4i64;
            'blk_7: {
                if ops::i64_le_u(l25, l26) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l26, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l24, l25, l26, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    s_i32_0 = l29;
                } else {
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    s_i32_0 = l33;
                }
            }
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                    l35 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l36, 16u32, 244i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l36, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l36, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l36, 19u32, 168i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l35, l36, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l37 = s_i32_0;
            'blk_10: {
                if l37 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l5, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l39 = l0;
                            l40 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, l39)?;
                            ops::i32_store8(vm, 0, l44, 4u32, l40)?;
                            ops::i32_store(vm, 0, l44, 8u32, l42)?;
                            ops::i32_store(vm, 0, l44, 12u32, l43)?;
                            l45 = l44;
                            return Ok(l45);
                        } else {
                        }
                    }
                    l46 = l0;
                    l47 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 40i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l50, 24u32, 3691035384780955748i64)?;
                    ops::i64_store(vm, 0, l50, 32u32, 7286935679126085689i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 29i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 8315177770693915250i64)?;
                    ops::i32_store8(vm, 0, l51, 24u32, 112i32)?;
                    ops::i32_store8(vm, 0, l51, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l51, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l51, 27u32, 115i32)?;
                    ops::i32_store8(vm, 0, l51, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l50, l51, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l53, 4u32, l47)?;
                    ops::i32_store(vm, 0, l53, 8u32, l49)?;
                    ops::i32_store(vm, 0, l53, 12u32, l52)?;
                    l54 = l53;
                    return Ok(l54);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l5, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l56 = l0;
            l57 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 52i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l60, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l60, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l60, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l60, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l60, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l60, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l60, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l60, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l56)?;
            ops::i32_store8(vm, 0, l62, 4u32, l57)?;
            ops::i32_store(vm, 0, l62, 8u32, l59)?;
            ops::i32_store(vm, 0, l62, 12u32, l61)?;
            l63 = l62;
            return Ok(l63);
        } else {
        }
    }
    l64 = l0;
    l65 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    l68 = l67;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i32_store(vm, 0, l69, 0u32, l64)?;
    ops::i32_store8(vm, 0, l69, 4u32, l65)?;
    ops::i32_store(vm, 0, l69, 8u32, l66)?;
    ops::i32_store(vm, 0, l69, 12u32, l68)?;
    l70 = l69;
    return Ok(l70);
    }

    #[inline(never)]
    pub fn f_41a17872f38f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, l1)?;
            ops::i32_store8(vm, 0, l4, 4u32, l2)?;
            ops::i32_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l6 = s_i32_0;
            l7 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l6)?;
            ops::i32_store8(vm, 0, l9, 4u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l12 = s_i32_0;
            l13 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 4708267632547209316i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 2325639042904902995i64)?;
            ops::i32_store8(vm, 0, l14, 40u32, 112i32)?;
            ops::i32_store8(vm, 0, l14, 41u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 42u32, 121i32)?;
            ops::i32_store8(vm, 0, l14, 43u32, 108i32)?;
            ops::i32_store8(vm, 0, l14, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l14, 45u32, 97i32)?;
            ops::i32_store8(vm, 0, l14, 46u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l18 = s_i32_0;
    l19 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, l18)?;
    ops::i32_store8(vm, 0, l21, 4u32, l19)?;
    ops::i32_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_08eeae167496_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_08eeae167496(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_08eeae167496_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_332ff1f852b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l3, 19u32, 134i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 2319411228337791812i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 8097862596032687976i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 2340029477534917217i64)?;
            ops::i32_store8(vm, 0, l8, 40u32, 100i32)?;
            ops::i32_store8(vm, 0, l8, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l8, 42u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l8, 44u32, 101i32)?;
            ops::i32_store8(vm, 0, l8, 45u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l7)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l12 = l2;
            l13 = 0i64;
            l14 = 4i64;
            'blk_3: {
                if ops::i64_le_u(l13, l14) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l14, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, l14, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l23 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l24 = s_i32_1;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l24, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l24, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l24, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l24, 19u32, 168i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l23, l24, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l25 = s_i32_0;
            'blk_6: {
                if l25 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l27 = l0;
                            l28 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                            l30 = l29;
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l32, 0u32, l27)?;
                            ops::i32_store8(vm, 0, l32, 4u32, l28)?;
                            ops::i32_store(vm, 0, l32, 8u32, l30)?;
                            ops::i32_store(vm, 0, l32, 12u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    l34 = l0;
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l38 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l38, 16u32, 2319411228337791812i64)?;
                    ops::i64_store(vm, 0, l38, 24u32, 7309940821043868261i64)?;
                    ops::i64_store(vm, 0, l38, 32u32, 7863396495837327475i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l39 = s_i32_1;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 7234308714703252577i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l38, l39, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l35)?;
                    ops::i32_store(vm, 0, l41, 8u32, l37)?;
                    ops::i32_store(vm, 0, l41, 12u32, l40)?;
                    l42 = l41;
                    return Ok(l42);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l44 = l0;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l48 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l48, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l48, 24u32, 3763092978818883684i64)?;
            ops::i64_store(vm, 0, l48, 32u32, 8391737126163521584i64)?;
            ops::i64_store(vm, 0, l48, 40u32, 8317708090562933280i64)?;
            ops::i32_store8(vm, 0, l48, 48u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l48, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l44)?;
            ops::i32_store8(vm, 0, l50, 4u32, l45)?;
            ops::i32_store(vm, 0, l50, 8u32, l47)?;
            ops::i32_store(vm, 0, l50, 12u32, l49)?;
            l51 = l50;
            return Ok(l51);
        } else {
        }
    }
    l52 = l0;
    l53 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, l52)?;
    ops::i32_store8(vm, 0, l57, 4u32, l53)?;
    ops::i32_store(vm, 0, l57, 8u32, l54)?;
    ops::i32_store(vm, 0, l57, 12u32, l56)?;
    l58 = l57;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_da4d734404c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l1 = s_i32_0;
            l2 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, l1)?;
            ops::i32_store8(vm, 0, l4, 4u32, l2)?;
            ops::i32_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 3763092978818883684i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 8391737126163521584i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 7021147305506194464i64)?;
            ops::i32_store8(vm, 0, l9, 48u32, 121i32)?;
            ops::i32_store8(vm, 0, l9, 49u32, 108i32)?;
            ops::i32_store8(vm, 0, l9, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 51u32, 97i32)?;
            ops::i32_store8(vm, 0, l9, 52u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l13 = s_i32_0;
    l14 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, l13)?;
    ops::i32_store8(vm, 0, l16, 4u32, l14)?;
    ops::i32_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_e5a38c894280_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    l4 = l5;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, s_i32_1, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l6, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_add(4i64, ops::i64_add(ops::i64_extend_i32_u(s_i32_2), ops::i64_extend_i32_u(s_i32_3)))), host)?;
    l8 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, l4, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 158i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 148i32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l8, l3, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l8, host)?;
    let __t0 = l0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 11usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e5a38c894280(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e5a38c894280_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3da758d6a373_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                    l6 = s_i32_0;
                    l7 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    l9 = l8;
                    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l6)?;
                    ops::i32_store8(vm, 0, l11, 4u32, l7)?;
                    ops::i32_store(vm, 0, l11, 8u32, l9)?;
                    ops::i32_store(vm, 0, l11, 12u32, l10)?;
                    l12 = l11;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
            l4 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
    l13 = s_i32_0;
    let __t0 = l3;
    let __t1 = l13;
    let __t2 = l2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_3da758d6a373(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3da758d6a373_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_774cb8cfe141(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_6;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l2;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l19 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l2, l19, host)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l21 = l2;
                                l22 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l23 = s_i32_0;
                                ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                l24 = l23;
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l26 = s_i32_0;
                                ops::i32_store(vm, 0, l26, 0u32, l21)?;
                                ops::i32_store8(vm, 0, l26, 4u32, l22)?;
                                ops::i32_store(vm, 0, l26, 8u32, l24)?;
                                ops::i32_store(vm, 0, l26, 12u32, l25)?;
                                l27 = l26;
                                return Ok(l27);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l28 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l28, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l29 = l2;
                                        l30 = 1i32;
                                        l31 = l28;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l32 = s_i32_0;
                                        ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                        ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                        l33 = l32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l34 = s_i32_0;
                                        ops::i32_store(vm, 0, l34, 0u32, l29)?;
                                        ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                                        ops::i32_store(vm, 0, l34, 8u32, l31)?;
                                        ops::i32_store(vm, 0, l34, 12u32, l33)?;
                                        l35 = l34;
                                        return Ok(l35);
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
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l36 = l2;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l36)?;
    ops::i32_store8(vm, 0, l42, 4u32, l37)?;
    ops::i32_store(vm, 0, l42, 8u32, l39)?;
    ops::i32_store(vm, 0, l42, 12u32, l41)?;
    l43 = l42;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_c0902ba29c11(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, s_i32_2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l4;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l16 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l16, host)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l18 = l4;
                                l19 = 0i32;
                                l20 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                l21 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l22 = s_i32_0;
                                ops::i32_store(vm, 0, l22, 0u32, l18)?;
                                ops::i32_store8(vm, 0, l22, 4u32, l19)?;
                                ops::i32_store8(vm, 0, l22, 5u32, l20)?;
                                ops::i32_store(vm, 0, l22, 8u32, l21)?;
                                l23 = l22;
                                return Ok(l23);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l24 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                        l25 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l2, host)?;
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                l26 = l4;
                                                l27 = 1i32;
                                                l28 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l29 = s_i32_0;
                                                ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                                ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                                l30 = l29;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                l31 = s_i32_0;
                                                ops::i32_store(vm, 0, l31, 0u32, l26)?;
                                                ops::i32_store8(vm, 0, l31, 4u32, l27)?;
                                                ops::i32_store8(vm, 0, l31, 5u32, l28)?;
                                                ops::i32_store(vm, 0, l31, 8u32, l30)?;
                                                l32 = l31;
                                                return Ok(l32);
                                            } else {
                                            }
                                        }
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
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l33 = l4;
    l34 = 1i32;
    l35 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l33)?;
    ops::i32_store8(vm, 0, l38, 4u32, l34)?;
    ops::i32_store8(vm, 0, l38, 5u32, l35)?;
    ops::i32_store(vm, 0, l38, 8u32, l37)?;
    l39 = l38;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_c9b21b4e896d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_6;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, s_i32_2, 1i32, l1, 0i32, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l7;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store8(vm, 0, l12, 5u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l19 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l19, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l7, l19, l2, host)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l7 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        'blk_6: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l21 = l20;
                                return Ok(l21);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l22 = l7;
                                l23 = 1i32;
                                l24 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l25 = s_i32_0;
                                ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                l26 = l25;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store(vm, 0, l27, 0u32, l22)?;
                                ops::i32_store8(vm, 0, l27, 4u32, l23)?;
                                ops::i32_store8(vm, 0, l27, 5u32, l24)?;
                                ops::i32_store(vm, 0, l27, 8u32, l26)?;
                                l28 = l27;
                                return Ok(l28);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l29 = l7;
    l30 = 1i32;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l29)?;
    ops::i32_store8(vm, 0, l34, 4u32, l30)?;
    ops::i32_store8(vm, 0, l34, 5u32, l31)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_4dc1fa60cdf9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l9)) != 0 {
                break 'blk_2;
            }
            l12 = 1114112i64;
            l13 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_2;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l11, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l16, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l16, s_i32_1);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
                    l17 = ops::i64_add(l11, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l17, l9) != 0 {
                            l18 = 1114112i64;
                            l19 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l20 = s_i32_3;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                            l11 = ops::i64_add(l17, 1i64);
                        } else {
                            l11 = l17;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            'blk_7: {
                if ops::i32_eq(l16, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l21, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            l22 = s_i32_1;
                            l23 = l15;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            l24 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l25 = s_i32_1;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l25, 16u32, l22)?;
                            ops::i32_store(vm, 0, l25, 20u32, l23)?;
                            ops::i32_store(vm, 0, l25, 24u32, l24)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l8, l25, l2, host)?;
                            l26 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l27 = l26;
                                    return Ok(l27);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                                            l29 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l29, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                            l11 = ops::i64_add(l11, 1i64);
                                            continue 'blk_3;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                                            l30 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l31 = l8;
    l32 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l31)?;
    ops::i32_store8(vm, 0, l34, 4u32, l32)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_e382a9ca6fc8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l11 = ops::i64_add(l5, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l11, l3) != 0 {
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l11, l14, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l5, 2i64), l3);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                                    l16 = 1114112i64;
                                    l17 = 0i64;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l18 = s_i32_3;
                                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l5, 2i64), l18, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                                    l5 = ops::i64_add(l5, 3i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, l1) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l15, host)?;
                            l5 = ops::i64_add(l11, 1i64);
                        } else {
                            l5 = l11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l19 = ops::i64_add(l5, 1i64);
                    'blk_9: {
                        if ops::i64_lt_u(l19, l3) != 0 {
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_3;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l19, l22, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                            l5 = ops::i64_add(l19, 1i64);
                        } else {
                            l5 = l19;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if l2 != 0 {
                            'blk_12: {
                                if ops::i64_eq(l5, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    'blk_13: {
                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l10, s_i32_1);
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
                }
            }
            l23 = s_i32_0;
            'blk_14: {
                if l23 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l24 = s_i32_0;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_dc61069ab2fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l5, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l15, 0i64, l19, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l20 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ge_u(l20, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l20, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l20, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l20, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l20, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l20, s_i32_1);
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
    l21 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_eq(l20, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l20, s_i32_1);
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l20, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l20, s_i32_1);
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(l20, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_14: {
                        if ops::i32_eq(l20, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l20, s_i32_1);
                        }
                    }
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    'blk_16: {
                        if ops::i32_eq(l20, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l20, s_i32_1);
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            'blk_18: {
                                if ops::i32_eq(l20, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l20, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l22 = s_i32_0;
    'blk_19: {
        if ops::i64_gt_u(l16, 0i64) != 0 {
            'blk_20: {
                if ops::i32_eqz(l21) != 0 {
                    'blk_21: {
                        if ops::i32_eqz(l22) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
                                    'blk_23: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l15, host)?;
                                            'blk_24: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
    l23 = s_i32_0;
    'blk_25: {
        if ops::i32_eqz(l23) != 0 {
            l24 = l12;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l24)?;
            ops::i32_store8(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l5, host)?;
    l30 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l15, l30, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l3, l4, host)?;
    l33 = s_i32_0;
    l34 = l12;
    l35 = 1i32;
    l36 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_76cbde9a8b23(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l8, l3) != 0 {
                            l9 = l4;
                            return Ok(l9);
                        } else {
                            l4 = ops::i64_add(l4, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l2;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_ece00e361bb4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = 1i64;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l5, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l9 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l9, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l9, s_i32_1) != 0 {
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l9, s_i32_1) != 0 {
                                    l4 = ops::i64_sub(l4, 1i64);
                                    'blk_7: {
                                        if ops::i64_eq(l4, 0i64) != 0 {
                                            l10 = l5;
                                            return Ok(l10);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l5 = ops::i64_add(l5, 1i64);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = l3;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e13b809af8b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_3, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l2, s_i32_3, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l1, 1i64), l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = ops::i64_lt_u(ops::i64_add(l1, 2i64), l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l14 = s_i32_0;
            l15 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l18 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l19 = s_i32_0;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l23 = s_i64_0;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_add(l23, 1i64), l3) != 0 {
            l24 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l25 = s_i32_0;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l30 = s_i32_0;
    l31 = ops::i64_add(l23, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i32_store(vm, 0, l32, 4u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_56b27a332ff4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_3, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l2, s_i32_3, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 4usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l8 = s_i64_0;
    'blk_2: {
        if ops::i64_ge_u(l8, l3) != 0 {
            l9 = 0i32;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1i32;
    l14 = ops::i64_add(l8, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_5b29f72f59cd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            'blk_2: {
                if ops::i32_eqz(l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_ne(l4, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l6) != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l5, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l16, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l16, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l16, host)?;
                        }
                    }
                }
            }
        }
    }
    l17 = s_i32_0;
    'blk_9: {
        if ops::i32_eqz(l17) != 0 {
            l18 = l13;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l18)?;
            ops::i32_store8(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l5, host)?;
    let __t0 = l13;
    let __t1 = l16;
    let __t2 = s_i32_2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 13usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_5b29f72f59cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5b29f72f59cd_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f22b62fd6d8e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_6;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, 1i32, s_i32_2, 1i32, l1, 0i32, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l4;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store8(vm, 0, l14, 4u32, l11)?;
            ops::i32_store8(vm, 0, l14, 5u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l22 = s_i32_0;
    l23 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l23, l22) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
            l24 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l25 = s_i32_0;
                'blk_5: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l25, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l26 = l4;
                        l27 = 1i32;
                        l28 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l29 = s_i32_0;
                        ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                        ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                        l30 = l29;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l31 = s_i32_0;
                        ops::i32_store(vm, 0, l31, 0u32, l26)?;
                        ops::i32_store8(vm, 0, l31, 4u32, l27)?;
                        ops::i32_store8(vm, 0, l31, 5u32, l28)?;
                        ops::i32_store(vm, 0, l31, 8u32, l30)?;
                        l32 = l31;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l33 = s_i32_0;
                        ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                        ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                        l34 = l33;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l35 = s_i32_0;
                        ops::i32_store(vm, 0, l35, 0u32, l32)?;
                        ops::i32_store(vm, 0, l35, 4u32, l34)?;
                        l36 = l35;
                        return Ok(l36);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l25, host)?;
            }
            l23 = ops::i32_add(l23, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    l37 = 1114112i64;
    l38 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_4;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l4, 1i32, s_i32_2, 0i32, l39, 1i32, l1, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l41 = l4;
            l42 = 0i32;
            l43 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l41)?;
            ops::i32_store8(vm, 0, l45, 4u32, l42)?;
            ops::i32_store8(vm, 0, l45, 5u32, l43)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l46)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    l53 = s_i32_0;
    l54 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l54, l53) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
            l55 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l56 = s_i32_0;
                'blk_11: {
                    if l2 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l56, l3, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_12: {
                    if s_i32_0 != 0 {
                        l57 = l4;
                        l58 = 1i32;
                        l59 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l60 = s_i32_0;
                        ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                        ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                        l61 = l60;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store(vm, 0, l62, 0u32, l57)?;
                        ops::i32_store8(vm, 0, l62, 4u32, l58)?;
                        ops::i32_store8(vm, 0, l62, 5u32, l59)?;
                        ops::i32_store(vm, 0, l62, 8u32, l61)?;
                        l63 = l62;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l64 = s_i32_0;
                        ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                        ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                        l65 = l64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l66 = s_i32_0;
                        ops::i32_store(vm, 0, l66, 0u32, l63)?;
                        ops::i32_store(vm, 0, l66, 4u32, l65)?;
                        l67 = l66;
                        return Ok(l67);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l56, host)?;
            }
            l54 = ops::i32_add(l54, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l68 = l4;
    l69 = 1i32;
    l70 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, l68)?;
    ops::i32_store8(vm, 0, l73, 4u32, l69)?;
    ops::i32_store8(vm, 0, l73, 5u32, l70)?;
    ops::i32_store(vm, 0, l73, 8u32, l72)?;
    l74 = l73;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l75 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l74)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l76, 4u32, l75)?;
    l77 = l76;
    return Ok(l77);
    }

    #[inline(never)]
    pub fn f_b646317657ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l31: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l4, l1, s_i32_2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l4;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store8(vm, 0, l11, 5u32, l9)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l17 = s_i32_0;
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
                s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l23 = l22;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l24 = s_i32_0;
                        ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                        ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                        l25 = l24;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l26 = s_i32_0;
                        ops::i32_store(vm, 0, l26, 0u32, l23)?;
                        ops::i32_store(vm, 0, l26, 4u32, l25)?;
                        l27 = l26;
                        return Ok(l27);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 5u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                l28 = s_i32_0;
                l29 = 0i32;
                l31 = 0i64;
                l32 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l33 = s_i32_0;
                ops::i64_store(vm, 0, l33, 0u32, l31)?;
                ops::i64_store(vm, 0, l33, 8u32, l32)?;
                l30 = l33;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l28, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l28, host)?;
                        l34 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l35 = l4;
                                l36 = 0i32;
                                l37 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                l38 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l39 = s_i32_0;
                                ops::i32_store(vm, 0, l39, 0u32, l35)?;
                                ops::i32_store8(vm, 0, l39, 4u32, l36)?;
                                ops::i32_store8(vm, 0, l39, 5u32, l37)?;
                                ops::i32_store(vm, 0, l39, 8u32, l38)?;
                                l40 = l39;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                l42 = l41;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l43 = s_i32_0;
                                ops::i32_store(vm, 0, l43, 0u32, l40)?;
                                ops::i32_store(vm, 0, l43, 4u32, l42)?;
                                l44 = l43;
                                return Ok(l44);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l29 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                l45 = 1114112i64;
                                l46 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l47 = s_i32_2;
                                ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, l47, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                l30 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                        l29 = 1i32;
                        l30 = l28;
                    }
                }
                'blk_11: {
                    if l29 != 0 {
                        'blk_12: {
                            if l2 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, l3, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_13: {
                            if s_i32_0 != 0 {
                                l48 = l4;
                                l49 = 1i32;
                                l50 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l51 = s_i32_0;
                                ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                l52 = l51;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l53 = s_i32_0;
                                ops::i32_store(vm, 0, l53, 0u32, l48)?;
                                ops::i32_store8(vm, 0, l53, 4u32, l49)?;
                                ops::i32_store8(vm, 0, l53, 5u32, l50)?;
                                ops::i32_store(vm, 0, l53, 8u32, l52)?;
                                l54 = l53;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l55 = s_i32_0;
                                ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                l56 = l55;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l57 = s_i32_0;
                                ops::i32_store(vm, 0, l57, 0u32, l54)?;
                                ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                l58 = l57;
                                return Ok(l58);
                            } else {
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l5, l30, host)?;
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l59 = l4;
    l60 = 1i32;
    l61 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l59)?;
    ops::i32_store8(vm, 0, l64, 4u32, l60)?;
    ops::i32_store8(vm, 0, l64, 5u32, l61)?;
    ops::i32_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    l66 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l67 = s_i32_0;
    ops::i32_store(vm, 0, l67, 0u32, l65)?;
    ops::i32_store(vm, 0, l67, 4u32, l66)?;
    l68 = l67;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_44293698fb63(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    l7 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l5;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l10)?;
            ops::i32_store8(vm, 0, l14, 4u32, l11)?;
            ops::i32_store8(vm, 0, l14, 5u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_5: {
                s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                l26 = 1114112i64;
                l27 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l28 = s_i32_4;
                ops::i64_store(vm, 0, l28, 0u32, l26)?;
                ops::i64_store(vm, 0, l28, 8u32, l27)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, 1i32, s_i32_2, 0i32, l28, 1i32, s_i32_6, host)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l30 = l5;
                        l31 = 0i32;
                        l32 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, l30)?;
                        ops::i32_store8(vm, 0, l34, 4u32, l31)?;
                        ops::i32_store8(vm, 0, l34, 5u32, l32)?;
                        ops::i32_store(vm, 0, l34, 8u32, l33)?;
                        l35 = l34;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l36 = s_i32_0;
                        ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                        ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                        l37 = l36;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l38 = s_i32_0;
                        ops::i32_store(vm, 0, l38, 0u32, l35)?;
                        ops::i32_store(vm, 0, l38, 4u32, l37)?;
                        l39 = l38;
                        return Ok(l39);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                l40 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                l41 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                l42 = s_i32_0;
                l43 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l43, l42) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l41, ops::i32_mul(l43, 4i32)), 0u32)?;
                        l44 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l45, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l45, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l47 = l5;
                                    l48 = 0i32;
                                    l49 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
                                    l50 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i32_store(vm, 0, l51, 0u32, l47)?;
                                    ops::i32_store8(vm, 0, l51, 4u32, l48)?;
                                    ops::i32_store8(vm, 0, l51, 5u32, l49)?;
                                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                                    l52 = l51;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, l52)?;
                                    ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                    l56 = l55;
                                    return Ok(l56);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                            l58 = 1114112i64;
                                            l59 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l60 = s_i32_2;
                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l57, 0i64, l60, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l61 = 1114112i64;
                                                    l62 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l63 = s_i32_2;
                                                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l57, 2i64, l63, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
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
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, l45, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                            'blk_16: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l65 = l64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    l67 = l66;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, l65)?;
                                    ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                    l69 = l68;
                                    return Ok(l69);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 5u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l70 = 1114112i64;
                                    l71 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l72 = s_i32_2;
                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l57, 1i64, l72, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    l73 = s_i32_0;
                                    'blk_18: {
                                        if l3 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l73, l4, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l74 = l5;
                                            l75 = 1i32;
                                            l76 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l77 = s_i32_0;
                                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                            l78 = l77;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l79 = s_i32_0;
                                            ops::i32_store(vm, 0, l79, 0u32, l74)?;
                                            ops::i32_store8(vm, 0, l79, 4u32, l75)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store8(vm, 0, l79, 5u32, l76)?;
                                            ops::i32_store(vm, 0, l79, 8u32, l78)?;
                                            l80 = l79;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l81 = s_i32_0;
                                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                            l82 = l81;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l83 = s_i32_0;
                                            ops::i32_store(vm, 0, l83, 0u32, l80)?;
                                            ops::i32_store(vm, 0, l83, 4u32, l82)?;
                                            l84 = l83;
                                            return Ok(l84);
                                        } else {
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l6, l73, host)?;
                                } else {
                                }
                            }
                        }
                        l43 = ops::i32_add(l43, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l85 = l5;
    l86 = 1i32;
    l87 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    l89 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, l85)?;
    ops::i32_store8(vm, 0, l90, 4u32, l86)?;
    ops::i32_store8(vm, 0, l90, 5u32, l87)?;
    ops::i32_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l6, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, l91)?;
    ops::i32_store(vm, 0, l93, 4u32, l92)?;
    l94 = l93;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_18e17033d154(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l88: i64 = 0i64;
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
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 2i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store8(vm, 0, l11, 5u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l13 = l3;
            l14 = 0i32;
            l15 = 0i32;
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
            ops::i32_store(vm, 0, l20, 0u32, l13)?;
            ops::i32_store8(vm, 0, l20, 4u32, l14)?;
            ops::i32_store8(vm, 0, l20, 5u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l22, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l23 = l3;
            l24 = 1i32;
            l25 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            l28 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l23)?;
            ops::i32_store8(vm, 0, l29, 4u32, l24)?;
            ops::i32_store8(vm, 0, l29, 5u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l32 = l3;
            l33 = 2i32;
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 8079569213543292985i64)?;
            ops::i32_store8(vm, 0, l35, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l35, 41u32, 121i32)?;
            ops::i32_store8(vm, 0, l35, 42u32, 108i32)?;
            ops::i32_store8(vm, 0, l35, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l35, 44u32, 97i32)?;
            ops::i32_store8(vm, 0, l35, 45u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l37 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l32)?;
            ops::i32_store8(vm, 0, l39, 4u32, l33)?;
            ops::i32_store8(vm, 0, l39, 5u32, l34)?;
            ops::i32_store(vm, 0, l39, 8u32, l36)?;
            ops::i32_store(vm, 0, l39, 12u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l41, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l42 = l3;
            l43 = 1i32;
            l44 = 0i32;
            l45 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l42)?;
            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
            ops::i32_store8(vm, 0, l48, 5u32, l44)?;
            ops::i32_store(vm, 0, l48, 8u32, l45)?;
            ops::i32_store(vm, 0, l48, 12u32, l47)?;
            l49 = l48;
            return Ok(l49);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l50 = l1;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l51 = s_i32_2;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l51, 16u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, l41, l51, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l53 = l3;
            l54 = 2i32;
            l55 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l53)?;
            ops::i32_store8(vm, 0, l59, 4u32, l54)?;
            ops::i32_store8(vm, 0, l59, 5u32, l55)?;
            ops::i32_store(vm, 0, l59, 8u32, l56)?;
            ops::i32_store(vm, 0, l59, 12u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l61 = l3;
            l62 = 0i32;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l61)?;
            ops::i32_store8(vm, 0, l68, 4u32, l62)?;
            ops::i32_store8(vm, 0, l68, 5u32, l63)?;
            ops::i32_store(vm, 0, l68, 8u32, l65)?;
            ops::i32_store(vm, 0, l68, 12u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l70, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l71 = l3;
            l72 = 0i32;
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l71)?;
            ops::i32_store8(vm, 0, l78, 4u32, l72)?;
            ops::i32_store8(vm, 0, l78, 5u32, l73)?;
            ops::i32_store(vm, 0, l78, 8u32, l75)?;
            ops::i32_store(vm, 0, l78, 12u32, l77)?;
            l79 = l78;
            return Ok(l79);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l70, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l70, host)?;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l80 = l3;
            l81 = 1i32;
            l82 = 0i32;
            l83 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store8(vm, 0, l86, 5u32, l82)?;
            ops::i32_store(vm, 0, l86, 8u32, l83)?;
            ops::i32_store(vm, 0, l86, 12u32, l85)?;
            l87 = l86;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l88 = 1114112i64;
            l89 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_2;
            ops::i64_store(vm, 0, l90, 0u32, l88)?;
            ops::i64_store(vm, 0, l90, 8u32, l89)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l70, 0i64, l90, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l91 = 1114112i64;
            l92 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l93 = s_i32_2;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l70, 0i64, l93, host)?;
            vm.deduct_1(host)?;
            l94 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, l94, l2, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l96 = l95;
                    return Ok(l96);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l97 = l3;
                    l98 = 1i32;
                    l99 = 0i32;
                    l100 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l97)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l98)?;
                    ops::i32_store8(vm, 0, l103, 5u32, l99)?;
                    ops::i32_store(vm, 0, l103, 8u32, l100)?;
                    ops::i32_store(vm, 0, l103, 12u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
        } else {
        }
    }
    l105 = l3;
    l106 = 0i32;
    l107 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    l109 = l108;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, l105)?;
    ops::i32_store8(vm, 0, l112, 4u32, l106)?;
    ops::i32_store8(vm, 0, l112, 5u32, l107)?;
    ops::i32_store(vm, 0, l112, 8u32, l109)?;
    ops::i32_store(vm, 0, l112, 12u32, l111)?;
    l113 = l112;
    return Ok(l113);
    }

    #[inline(never)]
    pub fn f_dcfb91efad95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 4708267568373264999i64)?;
            ops::i64_store(vm, 0, l8, 40u32, 8390891550143434067i64)?;
            ops::i32_store8(vm, 0, l8, 48u32, 104i32)?;
            ops::i32_store8(vm, 0, l8, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 51u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, l2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l3, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, l12, l16, l3, l4, l15, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l12;
            l19 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store8(vm, 0, l21, 4u32, l19)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    l23 = l12;
    l24 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, l23)?;
    ops::i32_store8(vm, 0, l26, 4u32, l24)?;
    ops::i32_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_4df58cab0814_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 4708267568373264999i64)?;
            ops::i32_store8(vm, 0, l8, 40u32, 83i32)?;
            ops::i32_store8(vm, 0, l8, 41u32, 77i32)?;
            ops::i32_store8(vm, 0, l8, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l8, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 45u32, 100i32)?;
            ops::i32_store8(vm, 0, l8, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l12;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = l12;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 4708267568373264967i64)?;
            ops::i64_store(vm, 0, l21, 24u32, 2334382411613228371i64)?;
            ops::i64_store(vm, 0, l21, 32u32, 7598543892943762281i64)?;
            ops::i64_store(vm, 0, l21, 40u32, 7955925892589447022i64)?;
            ops::i32_store8(vm, 0, l21, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l21, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l21, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l21, 52u32, 118i32)?;
            ops::i32_store8(vm, 0, l21, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i32_store8(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 0i64, l28, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l29 = 1114112i64;
                    l30 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_2;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 1i64, l31, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l33 = l34;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l35 = s_i32_0;
    l36 = l5;
    'blk_6: {
        if l32 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l37 = l12;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l39, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l39, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l39, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l39, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l40, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l39, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l45 = l12;
                    l46 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l46)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l50 = l12;
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l53, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l53, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l53, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l52, l53, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l54, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l55 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l51)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l33 = s_i32_0;
        } else {
            l58 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l59 = s_i32_2;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 16u32, l58)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l25, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l61 = l12;
                    l62 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l62)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
            l33 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l33, l3, host)?;
    l66 = s_i32_0;
    let __t0 = l12;
    let __t1 = l66;
    let __t2 = l3;
    let __t3 = l35;
    let __t4 = l36;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_4df58cab0814(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4df58cab0814_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
