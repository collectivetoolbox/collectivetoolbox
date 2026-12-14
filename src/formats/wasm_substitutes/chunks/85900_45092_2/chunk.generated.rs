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

//! Generated native Rust WebAssembly substitute chunk `85900_45092_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_c1817faff29c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = 0i32;
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            l4 = 1i32;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l6, l2, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                } else {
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
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l6, host)?;
                            l6 = s_i64_0;
                            l5 = 0i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_10: {
                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                    l6 = s_i64_0;
                                    'blk_11: {
                                        'blk_12: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                                break 'blk_11;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            l9 = s_i32_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                            l6 = s_i64_0;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_13: {
                                                if ops::i32_eq(l9, s_i32_1) != 0 {
                                                    break 'blk_11;
                                                } else {
                                                }
                                            }
                                            continue 'blk_12;
                                            break 'blk_12;
                                        }
                                    }
                                    l5 = 0i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_14: {
                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l6, s_i32_2, s_i32_3, host)?;
                                            l6 = s_i64_0;
                                            l5 = 0i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_15: {
                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                    l4 = 1i32;
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l6, s_i32_2, s_i32_3, host)?;
                                                    l6 = s_i64_0;
                                                    l5 = 0i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    'blk_16: {
                                                        if ops::i32_ne(l8, s_i32_1) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l8, 0i32, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l4 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_18: {
                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                                                }
                                                            }
                                                            'blk_19: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                    l10 = s_i64_0;
                                                                    'blk_20: {
                                                                        if ops::i64_lt_u(l10, l2) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_21: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l10, host)?;
                                                                            l11 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                                                            'blk_22: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_23: {
                                                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_24: {
                                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                    'blk_25: {
                                                                                        if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'blk_26: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 2i64, host)?;
                                                                            l12 = s_i64_0;
                                                                            'blk_27: {
                                                                                if ops::i64_lt_u(l12, l2) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            'blk_28: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l12, host)?;
                                                                                    l13 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                                                                                    'blk_29: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_30: {
                                                                                if ops::i32_eq(l8, s_i32_1) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 3i64, host)?;
                                                                                    l14 = s_i64_0;
                                                                                    'blk_31: {
                                                                                        if ops::i64_lt_u(l14, l2) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l14, host)?;
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                    'blk_32: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l14, host)?;
                                                                                            l15 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                                                                            'blk_33: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, s_i32_1, host)?;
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
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            l5 = ops::i32_eq(l8, s_i32_1);
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                            l6 = s_i64_0;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l7, host)?;
                                                            l16 = s_i32_0;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            'blk_34: {
                                                                if ops::i32_ne(l16, s_i32_1) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l16, l5, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_35: {
                                                                if s_i32_0 != 0 {
                                                                    l4 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            l5 = 0i32;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                            l6 = s_i64_0;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l3, host)?;
    l17 = s_i32_0;
    l18 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l17)?;
    ops::i32_store8(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_6743c4c1f1fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 3usize, l0, l3, l2, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            l5 = 1i32;
                            return Ok(l5);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                }
                            }
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                        }
                                    }
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                            l3 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            'blk_11: {
                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                    l3 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                    'blk_12: {
                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                            'blk_13: {
                                                                'blk_14: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                                                        break 'blk_13;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                                    l6 = s_i32_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                    l3 = s_i64_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                                            break 'blk_13;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    continue 'blk_14;
                                                                    break 'blk_14;
                                                                }
                                                            }
                                                        } else {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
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
    l7 = 0i32;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_f586e95d5032(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l3, l2, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                }
                            }
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_3 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_10: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                            l3 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_11: {
                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                    l3 = s_i64_0;
                                                    'blk_12: {
                                                        'blk_13: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                                                break 'blk_12;
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l5 = s_i32_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_14: {
                                                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                                                    break 'blk_12;
                                                                } else {
                                                                }
                                                            }
                                                            continue 'blk_13;
                                                            break 'blk_13;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 2i64, host)?;
                                                            l6 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l6, host)?;
                                                            l7 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                                                            'blk_16: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                                                                    l6 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l6, host)?;
                                                            l8 = s_i64_0;
                                                            'blk_17: {
                                                                if ops::i64_lt_u(l8, l2) != 0 {
                                                                    s_i64_0 = l8;
                                                                } else {
                                                                    s_i64_0 = l2;
                                                                }
                                                            }
                                                            l9 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l6, l9, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    l10 = 1i32;
                                                                    return Ok(l10);
                                                                } else {
                                                                }
                                                            }
                                                            l6 = l8;
                                                            'blk_19: {
                                                                if ops::i64_lt_u(l6, l2) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l6, host)?;
                                                                    l11 = s_i32_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                                                    l6 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                            'blk_21: {
                                                                'blk_22: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                                                        break 'blk_21;
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l6, host)?;
                                                                    l6 = s_i64_0;
                                                                    'blk_23: {
                                                                        if ops::i64_ge_u(l6, l2) != 0 {
                                                                            break 'blk_21;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                    l12 = s_i32_0;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, host)?;
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                                                            l6 = s_i64_0;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, host)?;
                                                                            'blk_25: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    break 'blk_21;
                                                                                } else {
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'blk_26: {
                                                                        if ops::i64_ge_u(l6, l2) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        }
                                                                    }
                                                                    'blk_27: {
                                                                        if s_i32_0 != 0 {
                                                                            break 'blk_21;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
                                                                    l6 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l6, host)?;
                                                                    l13 = s_i64_0;
                                                                    'blk_28: {
                                                                        if ops::i64_lt_u(l13, l2) != 0 {
                                                                            s_i64_0 = l13;
                                                                        } else {
                                                                            s_i64_0 = l2;
                                                                        }
                                                                    }
                                                                    l14 = s_i64_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l6, l14, host)?;
                                                                    'blk_29: {
                                                                        if s_i32_0 != 0 {
                                                                            l15 = 1i32;
                                                                            return Ok(l15);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l6 = l13;
                                                                    'blk_30: {
                                                                        if ops::i64_lt_u(l6, l2) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_31: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l6, host)?;
                                                                            l16 = s_i32_0;
                                                                            s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
                                                                            l6 = s_i64_0;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    continue 'blk_22;
                                                                    break 'blk_22;
                                                                }
                                                            }
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_3 = vm.get_mapped_i32(g_map, 15usize)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            'blk_32: {
                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                    'blk_33: {
                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                                                                        }
                                                                    }
                                                                    'blk_34: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                            l17 = s_i64_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l17, host)?;
                                                                            l18 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                                                                            'blk_35: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
                                                                                    l17 = s_i64_0;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l17, host)?;
                                                                            l19 = s_i64_0;
                                                                            'blk_36: {
                                                                                if ops::i64_lt_u(l19, l2) != 0 {
                                                                                    s_i64_0 = l19;
                                                                                } else {
                                                                                    s_i64_0 = l2;
                                                                                }
                                                                            }
                                                                            l20 = s_i64_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l17, l20, host)?;
                                                                            'blk_37: {
                                                                                if s_i32_0 != 0 {
                                                                                    l21 = 1i32;
                                                                                    return Ok(l21);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            l3 = l19;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                            'blk_38: {
                                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 3i64, host)?;
                                                                                    l22 = s_i64_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l22, host)?;
                                                                                    l23 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                                                                    'blk_39: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
                                                                                            l22 = s_i64_0;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l22, host)?;
                                                                                    l24 = s_i64_0;
                                                                                    'blk_40: {
                                                                                        if ops::i64_lt_u(l24, l2) != 0 {
                                                                                            s_i64_0 = l24;
                                                                                        } else {
                                                                                            s_i64_0 = l2;
                                                                                        }
                                                                                    }
                                                                                    l25 = s_i64_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l22, l25, host)?;
                                                                                    'blk_41: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l26 = 1i32;
                                                                                            return Ok(l26);
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    l3 = l24;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                    'blk_42: {
                                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 21usize)?;
                                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 22usize)?;
                                                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                            l27 = s_i64_0;
                                                                                            s_i32_0 = l0;
                                                                                            s_i64_1 = l3;
                                                                                            'blk_43: {
                                                                                                if ops::i64_lt_u(l27, l2) != 0 {
                                                                                                    s_i64_2 = l27;
                                                                                                } else {
                                                                                                    s_i64_2 = l2;
                                                                                                }
                                                                                            }
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                            'blk_44: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l28 = 1i32;
                                                                                                    return Ok(l28);
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                            l3 = l27;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                            'blk_45: {
                                                                                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 23usize)?;
                                                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 24usize)?;
                                                                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                                    l29 = s_i64_0;
                                                                                                    s_i32_0 = l0;
                                                                                                    s_i64_1 = l3;
                                                                                                    'blk_46: {
                                                                                                        if ops::i64_lt_u(l29, l2) != 0 {
                                                                                                            s_i64_2 = l29;
                                                                                                        } else {
                                                                                                            s_i64_2 = l2;
                                                                                                        }
                                                                                                    }
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                                    'blk_47: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l30 = 1i32;
                                                                                                            return Ok(l30);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    l3 = l29;
                                                                                                } else {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                                                                    'blk_48: {
                                                                                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 25usize)?;
                                                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 26usize)?;
                                                                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, s_i32_2, s_i32_3, host)?;
                                                                                                            l31 = s_i64_0;
                                                                                                            s_i32_0 = l0;
                                                                                                            s_i64_1 = l3;
                                                                                                            'blk_49: {
                                                                                                                if ops::i64_lt_u(l31, l2) != 0 {
                                                                                                                    s_i64_2 = l31;
                                                                                                                } else {
                                                                                                                    s_i64_2 = l2;
                                                                                                                }
                                                                                                            }
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                                                                                                            'blk_50: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l32 = 1i32;
                                                                                                                    return Ok(l32);
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                            l3 = l31;
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                                                                                            l3 = s_i64_0;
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
    l33 = 0i32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_4ce8ea2e61e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    l3 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l0;
            return Ok(l5);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l3 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l3, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l6 = l0;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
    l3 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l8, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                }
            }
            'blk_11: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l3, 1i64, host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l3 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l3, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l9 = l0;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l10 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
            l3 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l3, host)?;
    l3 = s_i64_0;
    'blk_15: {
        if ops::i64_ge_u(l3, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l11 = l0;
            return Ok(l11);
        } else {
        }
    }
    l12 = l3;
    l13 = l12;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l13, l1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l13, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l13, s_i32_2, s_i32_3, host)?;
            l13 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l13, host)?;
            l13 = s_i64_0;
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, 0i64, l12, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l13, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_482b9647a388(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    l4 = 0i64;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l1, host)?;
                    l4 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l7 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l7, s_i32_1) != 0 {
                                            break 'blk_6;
                                        } else {
                                        }
                                    }
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_9: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_11: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l6, s_i32_1);
                                        }
                                    }
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l4, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                            l4 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            'blk_14: {
                                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                                    l4 = s_i64_0;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_3 = vm.get_mapped_i32(g_map, 13usize)?;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l4, s_i32_2, s_i32_3, host)?;
                                                            l8 = s_i64_0;
                                                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l3, l4, host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, s_i32_1, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l4, l8, host)?;
                                                            l9 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
                                                            l10 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                                                            'blk_16: {
                                                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l5 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, l10, host)?;
                                                            l3 = l8;
                                                            l4 = l8;
                                                        } else {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                            l4 = s_i64_0;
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
    'blk_17: {
        if ops::i32_eqz(l5) != 0 {
            l11 = l0;
            return Ok(l11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l3, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f5d19fac29e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l5, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l3;
            return Ok(l6);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, s_i64_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l3;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
    l8 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l4, l8, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
    l10 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l9, l10) != 0 {
            l11 = l3;
            return Ok(l11);
        } else {
        }
    }
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 21i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l13, 20u32, 95i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l13, s_i32_1, host)?;
            l12 = s_i32_0;
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l5, 16i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, s_i64_0, host)?;
    l14 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l14, s_i32_1, host)?;
    s_i32_0 = l14;
    'blk_6: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l4, l8, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l4, l9, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l14, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l14, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l14, host)?;
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_5043a5a630bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, s_i32_1, host)?;
            l6 = s_i32_0;
            return Ok(l6);
        } else {
        }
    }
    'blk_3: {
        if ops::i64_gt_u(l1, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 1i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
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
    'blk_9: {
        if s_i32_0 != 0 {
            l7 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l7)?;
            ops::i32_store(vm, 0, l9, 20u32, l8)?;
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 2i64, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, s_i32_1, host)?;
            l10 = s_i32_0;
            return Ok(l10);
        } else {
        }
    }
    l11 = l0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e5a872064f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l6, host)?;
            l6 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l6, l4) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l6, s_i32_2, s_i32_3, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, l6, l7, host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_5: {
                if l5 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l8, 1i64, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l9 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eqz(l9) != 0 {
                    l11 = 0i32;
                    l12 = 0i64;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_9;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l2, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l8, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l11 = 1i32;
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l12, 1i64, host)?;
                            l12 = s_i64_0;
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                    'blk_12: {
                        if ops::i32_eqz(l11) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l2, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l3, l8, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l6 = l7;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_0b53eea44baf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_1), 32i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l5 = s_i32_0;
    s_i32_0 = l5;
    'blk_1: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l6, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l4, host)?;
    s_i32_0 = l5;
    'blk_3: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_feb7203473a2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l1, 1i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l5 = s_i32_0;
            l6 = l4;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l6, 0i64)) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 1i64, host)?;
                    l7 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 11u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l8, 11u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 11u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 11u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l9 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eqz(l9) != 0 {
                            break 'blk_4;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l6, l8, host)?;
                    l6 = l7;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l3, l6, l5, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_3266b4aa303a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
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
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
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
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l1, host)?;
    l5 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l5, l4) != 0 {
            l6 = 0i32;
            l7 = l3;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l5, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l13 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l13 = s_i32_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    l15 = l3;
                    l16 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l5, l11, l13, host)?;
    l19 = s_i64_0;
    'blk_4: {
        if ops::i64_gt_u(l19, l4) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l13, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            l21 = l3;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l5, l19, host)?;
    l25 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l26 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l27 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l29 = l30;
    'blk_6: {
        if ops::i64_ge_u(l26, l19) != 0 {
            l31 = 0i32;
            l32 = l3;
            l33 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
            l26 = s_i64_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l37 = 0i32;
                            l38 = l3;
                            l39 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
                            ops::i32_store(vm, 0, l40, 4u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            return Ok(l41);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l29, host)?;
                    l27 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                    l26 = s_i64_0;
                } else {
                    l42 = 0i32;
                    l43 = l3;
                    l44 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store(vm, 0, l45, 4u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
    l47 = s_i32_0;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l26, l19)) != 0 {
                break 'blk_10;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l26, host)?;
            l26 = s_i64_0;
            'blk_12: {
                if ops::i64_ge_u(l26, l19) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    break 'blk_10;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            'blk_14: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l49 = 0i32;
                    l50 = l3;
                    l51 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store(vm, 0, l52, 4u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l47, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l48, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
            l26 = s_i64_0;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l26, l19)) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    l54 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                            l26 = s_i64_0;
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l54, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l55 = 0i32;
                            l56 = l3;
                            l57 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                            ops::i32_store(vm, 0, l58, 4u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                    l26 = s_i64_0;
                    'blk_19: {
                        if ops::i64_ge_u(l26, l19) != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l26, host)?;
                            l60 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l61 = 0i32;
                                    l62 = l3;
                                    l63 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store8(vm, 0, l64, 0u32, l61)?;
                                    ops::i32_store(vm, 0, l64, 4u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    l65 = l64;
                                    return Ok(l65);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                            l26 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l26, host)?;
                            l66 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l67 = 0i32;
                                    l68 = l3;
                                    l69 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l68)?;
                                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                    l71 = l70;
                                    return Ok(l71);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l66, 8u32)?;
                            l26 = s_i64_0;
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l26, l19) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l26, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l26, 1i64, host)?;
                                    l26 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l26, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                                    'blk_25: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l73 = 0i32;
                                            l74 = l3;
                                            l75 = l1;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l76 = s_i32_0;
                                            ops::i32_store8(vm, 0, l76, 0u32, l73)?;
                                            ops::i32_store(vm, 0, l76, 4u32, l74)?;
                                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                            l77 = l76;
                                            return Ok(l77);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l72, 8u32)?;
                                    l26 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            continue 'blk_11;
            break 'blk_11;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, 1i64, host)?;
    l78 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l0, l26, l78, host)?;
    l79 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l0, s_i64_1, l78, host)?;
    l80 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l0, l26, l78, host)?;
    l81 = s_i32_0;
    l82 = 1i32;
    l83 = l12;
    l84 = l2;
    l85 = 1i32;
    l86 = l81;
    l87 = 0i32;
    l88 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
    l89 = s_i32_0;
    l90 = l27;
    l91 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l47, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    l94 = l93;
    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
    l95 = s_i32_0;
    l96 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    l98 = l97;
    l99 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l100 = s_i32_0;
    ops::i32_store8(vm, 0, l100, 0u32, l83)?;
    ops::i32_store8(vm, 0, l100, 1u32, l84)?;
    ops::i32_store8(vm, 0, l100, 2u32, l85)?;
    ops::i32_store8(vm, 0, l100, 3u32, l86)?;
    ops::i32_store8(vm, 0, l100, 4u32, l87)?;
    ops::i32_store8(vm, 0, l100, 5u32, l88)?;
    ops::i32_store(vm, 0, l100, 8u32, l89)?;
    ops::i32_store(vm, 0, l100, 12u32, l90)?;
    ops::i32_store(vm, 0, l100, 16u32, l91)?;
    ops::i32_store(vm, 0, l100, 20u32, l92)?;
    ops::i32_store(vm, 0, l100, 24u32, l94)?;
    ops::i32_store(vm, 0, l100, 28u32, l95)?;
    ops::i32_store(vm, 0, l100, 32u32, l96)?;
    ops::i32_store(vm, 0, l100, 36u32, l98)?;
    ops::i32_store(vm, 0, l100, 40u32, l99)?;
    l101 = l100;
    l102 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l103 = s_i32_0;
    ops::i32_store8(vm, 0, l103, 0u32, l82)?;
    ops::i32_store(vm, 0, l103, 4u32, l101)?;
    ops::i64_store(vm, 0, l103, 8u32, l102)?;
    l104 = l103;
    return Ok(l104);
    }

    #[inline(never)]
    pub fn f_cbb1dac18f82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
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
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l2, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l2, 1i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1i32;
    l17 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
    ops::i32_store(vm, 0, l18, 4u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_126afaf24fb6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l2, l1) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            l5 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 1u32, l4)?;
            ops::i32_store8(vm, 0, l6, 2u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l11 = 0i32;
                    l12 = 0i32;
                    l13 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l14, 1u32, l12)?;
                    ops::i32_store8(vm, 0, l14, 2u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l9 = s_i64_0;
            'blk_5: {
                if ops::i64_ge_u(l9, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l19, 1u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 2u32, l18)?;
                    l20 = l19;
                    return Ok(l20);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l9, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = 0i32;
                    l23 = 0i32;
                    l24 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 1u32, l23)?;
                    ops::i32_store8(vm, 0, l25, 2u32, l24)?;
                    l26 = l25;
                    return Ok(l26);
                } else {
                }
            }
            l27 = 1i32;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            l28 = s_i32_0;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l27)?;
            ops::i32_store8(vm, 0, l30, 1u32, l28)?;
            ops::i32_store8(vm, 0, l30, 2u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
            l32 = s_i64_0;
            'blk_13: {
                if ops::i64_lt_u(l32, l1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l33 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l34 = s_i32_0;
            l35 = 1i32;
            l36 = l33;
            l37 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l35)?;
            ops::i32_store8(vm, 0, l38, 1u32, l36)?;
            ops::i32_store8(vm, 0, l38, 2u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    l40 = 0i32;
    l41 = 0i32;
    l42 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l43 = s_i32_0;
    ops::i32_store8(vm, 0, l43, 0u32, l40)?;
    ops::i32_store8(vm, 0, l43, 1u32, l41)?;
    ops::i32_store8(vm, 0, l43, 2u32, l42)?;
    l44 = l43;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_3803cf171055(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l25: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l6, 0i64) != 0 {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, 0i64, host)?;
    l12 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l5, 0i64, 0i32, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l19 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l20 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    return Ok(l24);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, 1i64, host)?;
            l25 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l25, l6) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l25, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l25, 1i64, host)?;
                            l25 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l25, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l25, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l5, s_i64_1, host)?;
                                    l26 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                                    l25 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l27 = l25;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l25, l6)) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, l25, host)?;
                    l25 = s_i64_0;
                    'blk_12: {
                        if ops::i64_ge_u(l25, l6) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l5, l25, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 9usize, l5, l25, s_i32_2, s_i32_3, host)?;
                    l25 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l5, l27, l25, host)?;
            l28 = s_i32_0;
            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l6, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l5, l25, s_i64_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l29 = s_i32_0;
            l30 = 1i32;
            l31 = l0;
            l32 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            l33 = s_i32_0;
            l34 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 3u32)?;
            l35 = s_i32_0;
            l36 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l19, 20u32)?;
            l37 = s_i32_0;
            l38 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l19, 28u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 32u32)?;
            l40 = s_i32_0;
            l41 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l31)?;
            ops::i32_store(vm, 0, l42, 4u32, l32)?;
            ops::i32_store8(vm, 0, l42, 8u32, l33)?;
            ops::i32_store8(vm, 0, l42, 9u32, l34)?;
            ops::i32_store8(vm, 0, l42, 10u32, l35)?;
            ops::i32_store8(vm, 0, l42, 11u32, l36)?;
            ops::i32_store(vm, 0, l42, 12u32, l37)?;
            ops::i32_store(vm, 0, l42, 16u32, l38)?;
            ops::i32_store(vm, 0, l42, 20u32, l39)?;
            ops::i32_store(vm, 0, l42, 24u32, l40)?;
            ops::i32_store(vm, 0, l42, 28u32, l41)?;
            vm.deduct_1(host)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l44, 16u32, l43)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l30)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l5, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l49)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l5, 0i64, l6, host)?;
    l54 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
    l55 = s_i32_0;
    'blk_15: {
        if l4 != 0 {
            s_i32_0 = ops::i32_ne(l55, l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l56 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l56)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l1, host)?;
    l61 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l5, host)?;
    l62 = s_i32_0;
    l63 = 1i32;
    l64 = l0;
    l65 = l1;
    l66 = l55;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 1u32)?;
    l67 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l62, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l62, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 2u32)?;
    l69 = s_i32_0;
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
    l74 = l61;
    s_i32_2 = ops::i32_load(vm, 0, l62, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l62, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l75 = s_i32_0;
    l76 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, l64)?;
    ops::i32_store(vm, 0, l77, 4u32, l65)?;
    ops::i32_store8(vm, 0, l77, 8u32, l66)?;
    ops::i32_store8(vm, 0, l77, 9u32, l67)?;
    ops::i32_store8(vm, 0, l77, 10u32, l68)?;
    ops::i32_store8(vm, 0, l77, 11u32, l69)?;
    ops::i32_store(vm, 0, l77, 12u32, l71)?;
    ops::i32_store(vm, 0, l77, 16u32, l73)?;
    ops::i32_store(vm, 0, l77, 20u32, l74)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l77, 24u32, l75)?;
    ops::i32_store(vm, 0, l77, 28u32, l76)?;
    l78 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l79, 16u32, l78)?;
    l80 = l79;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l81 = s_i32_0;
    ops::i32_store8(vm, 0, l81, 0u32, l63)?;
    ops::i32_store(vm, 0, l81, 4u32, l80)?;
    l82 = l81;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_cc7342840c95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l2, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l3, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l3, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l4, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l4, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_6daaa5b81ea4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 96i64, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 100i32)?;
    l3 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 115i32)?;
    l5 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l7 = s_i32_2;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l6, l7, 0i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l8, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l8, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l8, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l8, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l8, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l8, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l9, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l11, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l11, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l12, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l12, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l12, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l12, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l12, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l12, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l13, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l13, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l14 = s_i32_1;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 107i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l16, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l16, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l16, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l16, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l16, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l16, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l17 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l17, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 114i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l19, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l19, 17u32, 101i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    l20 = s_i32_0;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_e364f1b3eb3b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 128i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 128i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_f796d63e4bc2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 128i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 128i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    l9 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
    l11 = s_i32_0;
    l12 = 0i32;
    l13 = l4;
    l14 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, l5)?;
    ops::i32_store(vm, 0, l15, 4u32, l6)?;
    ops::i32_store8(vm, 0, l15, 8u32, l7)?;
    ops::i32_store(vm, 0, l15, 12u32, l8)?;
    ops::i32_store8(vm, 0, l15, 16u32, l9)?;
    ops::i32_store(vm, 0, l15, 20u32, l10)?;
    ops::i32_store(vm, 0, l15, 24u32, l11)?;
    ops::i32_store8(vm, 0, l15, 28u32, l12)?;
    ops::i32_store(vm, 0, l15, 32u32, l13)?;
    ops::i32_store(vm, 0, l15, 36u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_41b846936818(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
                        l8 = s_i32_0;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_baa60ff20ce3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l6 = s_i32_0;
    l7 = 0i32;
    l8 = l5;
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
                s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l13 = l1;
                        l14 = l2;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                        l15 = s_i32_1;
                        ops::i32_store(vm, 0, l15, 0u32, l13)?;
                        ops::i32_store8(vm, 0, l15, 4u32, l14)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l15, host)?;
                        l7 = 1i32;
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l12, host)?;
                    }
                }
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_5: {
        if ops::i32_eqz(l7) != 0 {
            l16 = l1;
            l17 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i32_store8(vm, 0, l18, 4u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l18, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 128i64, host)?;
    l19 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, l3, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l6, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l19, l4, s_i32_2, host)?;
    l20 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l19, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 40i32, host)?;
    l22 = s_i32_0;
    vm.memory_copy(0, 0, l22, l20, 40i32, host)?;
    ops::i32_store(vm, 0, l22, 4u32, l21)?;
    l23 = l22;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_29d3f2450670(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), 3i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if l2 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_9b3ac3b339a5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            l5 = l2;
            l6 = 0i32;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l5)?;
            ops::i32_store8(vm, 0, l8, 8u32, l6)?;
            ops::i64_store(vm, 0, l8, 16u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, host)?;
    l10 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l11 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l11, l3) != 0 {
                    l12 = 0i32;
                    l13 = l2;
                    l14 = 1i32;
                    l15 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l12)?;
                    ops::i32_store(vm, 0, l16, 4u32, l13)?;
                    ops::i32_store8(vm, 0, l16, 8u32, l14)?;
                    ops::i64_store(vm, 0, l16, 16u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                }
            }
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l11, l2, host)?;
            l19 = s_i32_0;
            l20 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
            l21 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store8(vm, 0, l22, 8u32, l20)?;
            ops::i64_store(vm, 0, l22, 16u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l24 = 0i32;
            l25 = l2;
            l26 = 0i32;
            l27 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l24)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store8(vm, 0, l28, 8u32, l26)?;
            ops::i64_store(vm, 0, l28, 16u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    l30 = 1i32;
    l31 = l10;
    l32 = 0i32;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
    l33 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l34 = s_i32_0;
    ops::i32_store8(vm, 0, l34, 0u32, l30)?;
    ops::i32_store(vm, 0, l34, 4u32, l31)?;
    ops::i32_store8(vm, 0, l34, 8u32, l32)?;
    ops::i64_store(vm, 0, l34, 16u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_29352004f164(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_and(l1, 127i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                'blk_4: {
                    if ops::i64_eq(s_i64_0, l1) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l2, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l9 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
                        l10 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l11 = s_i32_0;
                        ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                        ops::i32_store(vm, 0, l11, 4u32, l10)?;
                        l12 = l11;
                        return Ok(l12);
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
    ops::i32_store(vm, 0, l16, 4u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_1320955cd644(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_and(l1, 127i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l5, host)?;
    l7 = l1;
    l8 = l2;
    l9 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l7)?;
    ops::i32_store(vm, 0, l10, 8u32, l8)?;
    ops::i32_store(vm, 0, l10, 12u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l6, l10, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 128i64, host)?;
    l11 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l11, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l11, l4, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l11, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_4c4bf2047e17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 16u32)?;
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
    s_i32_1 = ops::i32_load(vm, 0, l0, 20u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, 0i32, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l1, host)?;
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_ab453cee7542(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            l5 = l0;
            l6 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 51i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l14, 24u32, 7358959119379996772i64)?;
            ops::i64_store(vm, 0, l14, 32u32, 2339445674240470898i64)?;
            ops::i64_store(vm, 0, l14, 40u32, 8462580807739994727i64)?;
            ops::i32_store8(vm, 0, l14, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l14, 49u32, 114i32)?;
            ops::i32_store8(vm, 0, l14, 50u32, 121i32)?;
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
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l18, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l18, 0i64, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l19 = l0;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 48i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 8602282246972600136i64)?;
            ops::i64_store(vm, 0, l21, 24u32, 7142823840890119968i64)?;
            ops::i64_store(vm, 0, l21, 32u32, 8388354980832178273i64)?;
            ops::i64_store(vm, 0, l21, 40u32, 7234304299308949625i64)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l18, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l25 = l0;
            l26 = 0i32;
            l27 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l25)?;
            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    l30 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l3, l2, l18, host)?;
    l31 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
    l32 = s_i32_0;
    vm.memory_copy(0, 0, l32, l30, 40i32, host)?;
    ops::i32_store(vm, 0, l32, 0u32, l31)?;
    l33 = l32;
    l34 = l33;
    l35 = 1i32;
    l36 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_cda7eb35b04c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 8u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l1)?;
            ops::i32_store8(vm, 0, l7, 4u32, l2)?;
            ops::i32_store8(vm, 0, l7, 5u32, l3)?;
            ops::i32_store(vm, 0, l7, 8u32, l4)?;
            ops::i32_store(vm, 0, l7, 12u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    l9 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    l10 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    l11 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l12, 16u32, l9)?;
    ops::i32_store(vm, 0, l12, 20u32, l10)?;
    ops::i32_store(vm, 0, l12, 24u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l14;
            l16 = 0i32;
            l17 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l15)?;
            ops::i32_store8(vm, 0, l20, 4u32, l16)?;
            ops::i32_store8(vm, 0, l20, 5u32, l17)?;
            ops::i32_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l22, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l23 = l14;
            l24 = 1i32;
            l25 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l23)?;
            ops::i32_store8(vm, 0, l29, 4u32, l24)?;
            ops::i32_store8(vm, 0, l29, 5u32, l25)?;
            ops::i32_store(vm, 0, l29, 8u32, l26)?;
            ops::i32_store(vm, 0, l29, 12u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l22, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l31 = l14;
            l32 = 0i32;
            l33 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 54i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 8243593340033048676i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 7310575259401875553i64)?;
            ops::i64_store(vm, 0, l35, 40u32, 7309940791028313458i64)?;
            ops::i32_store8(vm, 0, l35, 48u32, 115i32)?;
            ops::i32_store8(vm, 0, l35, 49u32, 112i32)?;
            ops::i32_store8(vm, 0, l35, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l35, 51u32, 110i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l35, 52u32, 115i32)?;
            ops::i32_store8(vm, 0, l35, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l31)?;
            ops::i32_store8(vm, 0, l37, 4u32, l32)?;
            ops::i32_store8(vm, 0, l37, 5u32, l33)?;
            ops::i32_store(vm, 0, l37, 8u32, l34)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l22, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l39 = s_i32_0;
    l40 = l14;
    l41 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l42 = s_i32_0;
    vm.memory_copy(0, 0, l42, l40, 40i32, host)?;
    ops::i32_store8(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    l44 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l45 = s_i32_0;
    vm.memory_copy(0, 0, l45, l43, 40i32, host)?;
    ops::i32_store(vm, 0, l45, 12u32, l44)?;
    l46 = l45;
    l47 = l46;
    l48 = 1i32;
    l49 = 1i32;
    l50 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    l52 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, l47)?;
    ops::i32_store8(vm, 0, l53, 4u32, l48)?;
    ops::i32_store8(vm, 0, l53, 5u32, l49)?;
    ops::i32_store(vm, 0, l53, 8u32, l50)?;
    ops::i32_store(vm, 0, l53, 12u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_614ca94587a3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l21, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l22 = l9;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 2321661928639849284i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 7305815396256213360i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 7598807740088280165i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 7310595060052026742i64)?;
            ops::i32_store8(vm, 0, l24, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l24, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l24, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l24, 51u32, 114i32)?;
            ops::i32_store8(vm, 0, l24, 52u32, 97i32)?;
            ops::i32_store8(vm, 0, l24, 53u32, 112i32)?;
            ops::i32_store8(vm, 0, l24, 54u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l22)?;
            ops::i32_store8(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l1, l21, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l28 = l9;
            l29 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l28)?;
            ops::i32_store8(vm, 0, l32, 4u32, l29)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 16u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 20u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l34 = l9;
            l35 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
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
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l41 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
    l42 = s_i32_0;
    l43 = 1i32;
    l44 = l1;
    l45 = 1i32;
    l46 = l1;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
    l47 = s_i32_0;
    l48 = 0i32;
    l49 = l40;
    l50 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, l41)?;
    ops::i32_store(vm, 0, l51, 4u32, l42)?;
    ops::i32_store8(vm, 0, l51, 8u32, l43)?;
    ops::i32_store(vm, 0, l51, 12u32, l44)?;
    ops::i32_store8(vm, 0, l51, 16u32, l45)?;
    ops::i32_store(vm, 0, l51, 20u32, l46)?;
    ops::i32_store(vm, 0, l51, 24u32, l47)?;
    ops::i32_store8(vm, 0, l51, 28u32, l48)?;
    ops::i32_store(vm, 0, l51, 32u32, l49)?;
    ops::i32_store(vm, 0, l51, 36u32, l50)?;
    l52 = l51;
    l53 = l52;
    l54 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, l53)?;
    ops::i32_store8(vm, 0, l57, 4u32, l54)?;
    ops::i32_store(vm, 0, l57, 8u32, l56)?;
    l58 = l57;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_2224f9f023d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l14 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l14)?;
    ops::i32_store(vm, 0, l16, 20u32, l15)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l16, s_i32_1, 0i32, host)?;
    l17 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    l18 = s_i32_1;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    l19 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l20 = s_i32_1;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 16u32, l18)?;
    ops::i32_store(vm, 0, l20, 20u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l23;
            l25 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l24)?;
            ops::i32_store8(vm, 0, l27, 4u32, l25)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l29, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l30 = l23;
            s_i32_0 = ops::i32_load(vm, 0, l23, 24u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_3;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l1, 2i32, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l33 = s_i32_0;
            vm.memory_copy(0, 0, l33, l30, 40i32, host)?;
            ops::i32_store(vm, 0, l33, 24u32, l32)?;
            l34 = l33;
            l35 = l34;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l35)?;
            ops::i32_store8(vm, 0, l39, 4u32, l36)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l29, 0i64, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l41, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l42 = l23;
            l43 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l44, 24u32, 8029390882756239460i64)?;
            ops::i64_store(vm, 0, l44, 32u32, 7017296949495752036i64)?;
            ops::i64_store(vm, 0, l44, 40u32, 8102931695414372724i64)?;
            ops::i32_store8(vm, 0, l44, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l44, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l44, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l44, 51u32, 101i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l42)?;
            ops::i32_store8(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
    l48 = s_i32_0;
    l49 = l23;
    s_i32_0 = ops::i32_load(vm, 0, l23, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l1, 1i32, l48, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
    l51 = s_i32_0;
    vm.memory_copy(0, 0, l51, l49, 40i32, host)?;
    ops::i32_store(vm, 0, l51, 24u32, l50)?;
    l52 = l51;
    l53 = l52;
    l54 = 1i32;
    l55 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, l53)?;
    ops::i32_store8(vm, 0, l56, 4u32, l54)?;
    ops::i32_store(vm, 0, l56, 8u32, l55)?;
    l57 = l56;
    return Ok(l57);
    }

    #[inline(never)]
    pub fn f_7a90ce056d3f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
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
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l10 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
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
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l13)?;
            ops::i32_store8(vm, 0, l18, 4u32, l14)?;
            ops::i32_store(vm, 0, l18, 8u32, l16)?;
            ops::i32_store(vm, 0, l18, 12u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    l21 = ops::i64_extend_i32_u(s_i32_0);
    'blk_3: {
        if ops::i64_lt_u(l21, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l20, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l21, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l20, s_i64_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l22 = l12;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 8675375954307194980i64)?;
            ops::i64_store(vm, 0, l26, 32u32, 7308057365108253537i64)?;
            ops::i64_store(vm, 0, l26, 40u32, 8316297072756727918i64)?;
            ops::i32_store8(vm, 0, l26, 48u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l22)?;
            ops::i32_store8(vm, 0, l28, 4u32, l23)?;
            ops::i32_store(vm, 0, l28, 8u32, l25)?;
            ops::i32_store(vm, 0, l28, 12u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l30 = s_i32_0;
    l31 = 1i64;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l21, 1i64, host)?;
    l32 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l31, l32)) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l20, l31, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l34 = l12;
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l38, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l38, 24u32, 7021710427606238281i64)?;
                    ops::i64_store(vm, 0, l38, 32u32, 3275352099288064119i64)?;
                    ops::i64_store(vm, 0, l38, 40u32, 7596482329987215220i64)?;
                    ops::i32_store8(vm, 0, l38, 48u32, 115i32)?;
                    ops::i32_store8(vm, 0, l38, 49u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l38, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l40, 4u32, l35)?;
                    ops::i32_store(vm, 0, l40, 8u32, l37)?;
                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                    l41 = l40;
                    return Ok(l41);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l30, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
            l31 = s_i64_0;
            'blk_9: {
                if ops::i64_lt_u(l31, l32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l20, l31, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l42 = l12;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l46, 16u32, 2334956331002456397i64)?;
                            ops::i64_store(vm, 0, l46, 24u32, 7575109760129721156i64)?;
                            ops::i64_store(vm, 0, l46, 32u32, 2338603376795000942i64)?;
                            ops::i32_store8(vm, 0, l46, 40u32, 73i32)?;
                            ops::i32_store8(vm, 0, l46, 41u32, 68i32)?;
                            ops::i32_store8(vm, 0, l46, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l46, 43u32, 108i32)?;
                            ops::i32_store8(vm, 0, l46, 44u32, 105i32)?;
                            ops::i32_store8(vm, 0, l46, 45u32, 115i32)?;
                            ops::i32_store8(vm, 0, l46, 46u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l46, host)?;
                            l47 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l48, 4u32, l43)?;
                            ops::i32_store(vm, 0, l48, 8u32, l45)?;
                            ops::i32_store(vm, 0, l48, 12u32, l47)?;
                            l49 = l48;
                            return Ok(l49);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, 1i64, host)?;
                    l31 = s_i64_0;
                } else {
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l50 = l12;
    l51 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    l54 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, l50)?;
    ops::i32_store8(vm, 0, l55, 4u32, l51)?;
    ops::i32_store(vm, 0, l55, 8u32, l52)?;
    ops::i32_store(vm, 0, l55, 12u32, l54)?;
    l56 = l55;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_1710d5475c25(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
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
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l4, l13, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l5, s_i32_1, 1i32, host)?;
            l5 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l13, 1i64, host)?;
            l13 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    l16 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l17 = s_i32_1;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l17, 16u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l17, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = l19;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l20)?;
            ops::i32_store8(vm, 0, l25, 4u32, l21)?;
            ops::i32_store(vm, 0, l25, 8u32, l23)?;
            ops::i32_store(vm, 0, l25, 12u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l28 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_lt_u(l28, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l27, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l28, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l27, s_i64_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l29 = l19;
            l30 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 8029953832709660772i64)?;
            ops::i64_store(vm, 0, l33, 32u32, 8223699807649756275i64)?;
            ops::i32_store8(vm, 0, l33, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 41u32, 115i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l33, 42u32, 112i32)?;
            ops::i32_store8(vm, 0, l33, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l33, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l33, 45u32, 115i32)?;
            ops::i32_store8(vm, 0, l33, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l33, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l29)?;
            ops::i32_store8(vm, 0, l35, 4u32, l30)?;
            ops::i32_store(vm, 0, l35, 8u32, l32)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 16i64, host)?;
    l37 = s_i32_0;
    l38 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l28, 1i64, host)?;
    l39 = s_i64_0;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l38, l39)) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l27, l38, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l40 = l19;
                    l41 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l44, 24u32, 2321378241474151456i64)?;
                    ops::i64_store(vm, 0, l44, 32u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l44, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l44, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l44, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l44, 43u32, 105i32)?;
                    ops::i32_store8(vm, 0, l44, 44u32, 110i32)?;
                    ops::i32_store8(vm, 0, l44, 45u32, 103i32)?;
                    ops::i32_store8(vm, 0, l44, 46u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l44, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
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
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l38, 1i64, host)?;
            l38 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l27, l38, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l49 = l19;
                    l50 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 2325063711118880622i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l53, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l53, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l53, 43u32, 105i32)?;
                    ops::i32_store8(vm, 0, l53, 44u32, 110i32)?;
                    ops::i32_store8(vm, 0, l53, 45u32, 103i32)?;
                    ops::i32_store8(vm, 0, l53, 46u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l53, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l55, 4u32, l50)?;
                    ops::i32_store(vm, 0, l55, 8u32, l52)?;
                    ops::i32_store(vm, 0, l55, 12u32, l54)?;
                    l56 = l55;
                    return Ok(l56);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l48, 16u32)?;
            l38 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l27, l38, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l58 = l19;
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l62, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 2334956330985747232i64)?;
                    ops::i64_store(vm, 0, l62, 32u32, 8079588991912930921i64)?;
                    ops::i32_store8(vm, 0, l62, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l62, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l62, 42u32, 116i32)?;
                    ops::i32_store8(vm, 0, l62, 43u32, 105i32)?;
                    ops::i32_store8(vm, 0, l62, 44u32, 110i32)?;
                    ops::i32_store8(vm, 0, l62, 45u32, 103i32)?;
                    ops::i32_store8(vm, 0, l62, 46u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l59)?;
                    ops::i32_store(vm, 0, l64, 8u32, l61)?;
                    ops::i32_store(vm, 0, l64, 12u32, l63)?;
                    l65 = l64;
                    return Ok(l65);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l57, 16u32)?;
            l38 = s_i64_0;
            'blk_15: {
                if ops::i64_ge_u(l38, l39) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l27, l38, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l66 = l19;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 2334956331002456397i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 7575116357249819460i64)?;
                    ops::i64_store(vm, 0, l70, 32u32, 8029953832709660782i64)?;
                    ops::i32_store8(vm, 0, l70, 40u32, 115i32)?;
                    ops::i32_store8(vm, 0, l70, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l70, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l70, 43u32, 110i32)?;
                    ops::i32_store8(vm, 0, l70, 44u32, 103i32)?;
                    ops::i32_store8(vm, 0, l70, 45u32, 115i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l70, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l72, 4u32, l67)?;
                    ops::i32_store(vm, 0, l72, 8u32, l69)?;
                    ops::i32_store(vm, 0, l72, 12u32, l71)?;
                    l73 = l72;
                    return Ok(l73);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l38, 1i64, host)?;
            l38 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
            l74 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l57, 8u32)?;
            l75 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l76 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 0u32, l74)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l37, l76, host)?;
            'blk_17: {
                if ops::i64_lt_u(l38, l39) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l27, l38, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l77 = l19;
                            l78 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 30i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 30i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l81, 16u32, 2334956331002456397i64)?;
                            ops::i64_store(vm, 0, l81, 24u32, 7575109760129721156i64)?;
                            ops::i64_store(vm, 0, l81, 32u32, 8029953832709660782i64)?;
                            ops::i32_store8(vm, 0, l81, 40u32, 115i32)?;
                            ops::i32_store8(vm, 0, l81, 41u32, 116i32)?;
                            ops::i32_store8(vm, 0, l81, 42u32, 105i32)?;
                            ops::i32_store8(vm, 0, l81, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l81, 44u32, 103i32)?;
                            ops::i32_store8(vm, 0, l81, 45u32, 115i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l81, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l77)?;
                            ops::i32_store8(vm, 0, l83, 4u32, l78)?;
                            ops::i32_store(vm, 0, l83, 8u32, l80)?;
                            ops::i32_store(vm, 0, l83, 12u32, l82)?;
                            l84 = l83;
                            return Ok(l84);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l38, 1i64, host)?;
                    l38 = s_i64_0;
                } else {
                }
            }
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l85 = l19;
    l86 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l37, host)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    l89 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, l85)?;
    ops::i32_store8(vm, 0, l90, 4u32, l86)?;
    ops::i32_store(vm, 0, l90, 8u32, l87)?;
    ops::i32_store(vm, 0, l90, 12u32, l89)?;
    l91 = l90;
    return Ok(l91);
    }

    #[inline(never)]
    pub fn f_6e4beaca4257(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1024i64;
    l3 = l0;
    l4 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l9, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l10 = ops::i64_extend_i32_u(s_i32_0);
            'blk_4: {
                if ops::i64_eq(l10, 0i64) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l9, host)?;
            'blk_5: {
                if ops::i64_lt_u(l10, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l9, s_i64_1, host)?;
            l11 = s_i32_0;
            l4 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l5 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = l3;
    l13 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, l12)?;
    ops::i32_store8(vm, 0, l17, 4u32, l13)?;
    ops::i32_store(vm, 0, l17, 8u32, l14)?;
    ops::i32_store(vm, 0, l17, 12u32, l16)?;
    l18 = l17;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_b8d3d56a40ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = l1;
            l5 = l1;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l4)?;
            ops::i32_store(vm, 0, l7, 8u32, l5)?;
            ops::i32_store(vm, 0, l7, 12u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l2, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            l11 = l1;
            l12 = l1;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l9, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = l1;
            l19 = l1;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l17)?;
            ops::i32_store(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l19)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    l23 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l23)?;
    ops::i32_store(vm, 0, l27, 4u32, l24)?;
    ops::i32_store(vm, 0, l27, 8u32, l25)?;
    ops::i32_store(vm, 0, l27, 12u32, l26)?;
    l28 = l27;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_b289300d4424(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            l2 = s_i32_0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 5i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, 1i64, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    l4 = s_i32_0;
                    return Ok(l4);
                } else {
                }
            }
        } else {
        }
    }
    l5 = 0i32;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_8f09377f486d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 3i32, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = 1i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l10)?;
            ops::i32_store8(vm, 0, l15, 4u32, l11)?;
            ops::i32_store8(vm, 0, l15, 5u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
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
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, 3i32, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, l1, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l26 = l24;
            l27 = 0i32;
            l28 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l26)?;
            ops::i32_store8(vm, 0, l30, 4u32, l27)?;
            ops::i32_store8(vm, 0, l30, 5u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 2i32, host)?;
            l24 = s_i32_0;
            l32 = l24;
            l33 = 1i32;
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l32)?;
            ops::i32_store8(vm, 0, l37, 4u32, l33)?;
            ops::i32_store8(vm, 0, l37, 5u32, l34)?;
            ops::i32_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    l39 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l1, host)?;
    l40 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = ops::i32_load(vm, 0, l24, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l40, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    vm.deduct_1(host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
    l43 = s_i32_0;
    l44 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l44, l43) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 4i32)), 0u32)?;
            l45 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l1, host)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l45, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_8f09377f486d(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        l46 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l47 = l46;
                                return Ok(l47);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l46, 5u32)?;
                        'blk_12: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 2i32, host)?;
                                l24 = s_i32_0;
                                l48 = l24;
                                l49 = 1i32;
                                l50 = 0i32;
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
                                return Ok(l54);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l44 = ops::i32_add(l44, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l24, 36u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, l40, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
    l56 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
    l57 = s_i32_0;
    l58 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l58, l57) != 0 {
                break 'blk_13;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
            l59 = s_i32_0;
            'blk_15: {
                s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l1, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_8f09377f486d(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        l60 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
                        'blk_17: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l61 = l60;
                                return Ok(l61);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l60, 5u32)?;
                        'blk_18: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 2i32, host)?;
                                l24 = s_i32_0;
                                l62 = l24;
                                l63 = 1i32;
                                l64 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l65 = s_i32_0;
                                ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                l66 = l65;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l67 = s_i32_0;
                                ops::i32_store(vm, 0, l67, 0u32, l62)?;
                                ops::i32_store8(vm, 0, l67, 4u32, l63)?;
                                ops::i32_store8(vm, 0, l67, 5u32, l64)?;
                                ops::i32_store(vm, 0, l67, 8u32, l66)?;
                                l68 = l67;
                                return Ok(l68);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l58 = ops::i32_add(l58, 1i32);
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l39, host)?;
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 0u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
            l70 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l69, 12u32)?;
            l72 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, s_i32_1, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l71, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l71, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_8f09377f486d(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l73 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l74 = l73;
                            return Ok(l74);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 5u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 2i32, host)?;
                            l24 = s_i32_0;
                            l75 = l24;
                            l76 = 1i32;
                            l77 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, l75)?;
                            ops::i32_store8(vm, 0, l80, 4u32, l76)?;
                            ops::i32_store8(vm, 0, l80, 5u32, l77)?;
                            ops::i32_store(vm, 0, l80, 8u32, l79)?;
                            l81 = l80;
                            return Ok(l81);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, s_i32_1, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l72, s_i32_1, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l71, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l71, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, l82, host)?;
                            l83 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l84 = l24;
                                    l85 = 0i32;
                                    l86 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, l84)?;
                                    ops::i32_store8(vm, 0, l88, 4u32, l85)?;
                                    ops::i32_store8(vm, 0, l88, 5u32, l86)?;
                                    ops::i32_store(vm, 0, l88, 8u32, l87)?;
                                    l89 = l88;
                                    return Ok(l89);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_8f09377f486d(vm, dispatch, g_map, c_map, l24, l82, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l90 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                                    'blk_30: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l91 = l90;
                                            return Ok(l91);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 5u32)?;
                                    'blk_31: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 2i32, host)?;
                                            l24 = s_i32_0;
                                            l92 = l24;
                                            l93 = 1i32;
                                            l94 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l95 = s_i32_0;
                                            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                            l96 = l95;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l97 = s_i32_0;
                                            ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                            ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                            ops::i32_store8(vm, 0, l97, 5u32, l94)?;
                                            ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                            l98 = l97;
                                            return Ok(l98);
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
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l24, l1, 1i32, host)?;
    l24 = s_i32_0;
    l99 = l24;
    l100 = 1i32;
    l101 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
    l103 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l104 = s_i32_0;
    ops::i32_store(vm, 0, l104, 0u32, l99)?;
    ops::i32_store8(vm, 0, l104, 4u32, l100)?;
    ops::i32_store8(vm, 0, l104, 5u32, l101)?;
    ops::i32_store(vm, 0, l104, 8u32, l103)?;
    l105 = l104;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_3c4cc0e311af_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            l5 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l3;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    let __t0 = l3;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_3c4cc0e311af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3c4cc0e311af_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b8cddb8e90c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l2;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l10, host)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l12 = l3;
                        l13 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l14 = s_i32_0;
                        ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                        ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                        l15 = l14;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                        l16 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l10, host)?;
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l19 = l3;
    l20 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, l19)?;
    ops::i32_store8(vm, 0, l24, 4u32, l20)?;
    ops::i32_store(vm, 0, l24, 8u32, l21)?;
    ops::i32_store(vm, 0, l24, 12u32, l23)?;
    l25 = l24;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_5349098fe65b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 3i64, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, l1, host)?;
    'blk_1: {
        if l2 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, l3, host)?;
        } else {
        }
    }
    'blk_2: {
        if l4 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, l5, host)?;
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i32_1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l1, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                'blk_9: {
                                    if ops::i32_eqz(l2) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l3, host)?;
                                    }
                                }
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        'blk_11: {
                                            if ops::i32_eqz(l4) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l5, host)?;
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
                'blk_12: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l8, l23, host)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                        'blk_13: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l25 = l8;
                                l26 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l27 = s_i32_0;
                                ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                l28 = l27;
                                s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                                l29 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l30 = s_i32_0;
                                ops::i32_store(vm, 0, l30, 0u32, l25)?;
                                ops::i32_store8(vm, 0, l30, 4u32, l26)?;
                                ops::i32_store(vm, 0, l30, 8u32, l28)?;
                                ops::i32_store(vm, 0, l30, 12u32, l29)?;
                                l31 = l30;
                                return Ok(l31);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 5u32)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                l32 = l23;
                                s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                                l33 = s_i32_1;
                                s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
                                l34 = s_i32_1;
                                s_i32_1 = ops::i32_load(vm, 0, l22, 12u32)?;
                                l35 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l36 = s_i32_1;
                                ops::i32_store(vm, 0, l36, 0u32, l32)?;
                                ops::i32_store(vm, 0, l36, 4u32, l33)?;
                                ops::i32_store(vm, 0, l36, 8u32, l34)?;
                                ops::i32_store(vm, 0, l36, 12u32, l35)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l16, l36, host)?;
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l37 = l8;
    l38 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
    ops::i32_store(vm, 0, l42, 8u32, l39)?;
    ops::i32_store(vm, 0, l42, 12u32, l41)?;
    l43 = l42;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_be850da39f76(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, 1i32, l1, 1i32, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l5;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                l19 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l5, s_i32_1, 1i32, s_i32_3, 0i32, l3, host)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l21 = l5;
                        l22 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l23 = s_i32_0;
                        ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                        ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                        l24 = l23;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 12u32)?;
                        l25 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                l30 = s_i32_0;
                l31 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l31, l30) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                        l32 = s_i32_0;
                        'blk_8: {
                            l33 = l19;
                            s_i32_1 = ops::i32_load(vm, 0, l32, 12u32)?;
                            l34 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l35 = s_i32_1;
                            ops::i32_store(vm, 0, l35, 0u32, l33)?;
                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l35, host)?;
                        }
                        l31 = ops::i32_add(l31, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l36 = l5;
    l37 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l36)?;
    ops::i32_store8(vm, 0, l41, 4u32, l37)?;
    ops::i32_store(vm, 0, l41, 8u32, l38)?;
    ops::i32_store(vm, 0, l41, 12u32, l40)?;
    l42 = l41;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_4157d1e2bece(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_5 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, 1i32, s_i32_3, 0i32, s_i32_5, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            l3 = s_i32_0;
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l3)?;
            ops::i32_store8(vm, 0, l7, 4u32, l4)?;
            ops::i32_store8(vm, 0, l7, 5u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l9 = s_i32_0;
    l10 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l11 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, l9)?;
    ops::i32_store8(vm, 0, l14, 4u32, l10)?;
    ops::i32_store8(vm, 0, l14, 5u32, l11)?;
    ops::i32_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_b0297e916f03(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
                        l8 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l12)?;
    ops::i32_store(vm, 0, l15, 4u32, l14)?;
    l16 = l15;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_994227ec8a0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    l5 = s_i32_0;
    l6 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l11 = l0;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l12 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l12, l5, host)?;
    l13 = l1;
    l14 = l2;
    l15 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, l13)?;
    ops::i32_store8(vm, 0, l16, 4u32, l14)?;
    ops::i32_store(vm, 0, l16, 8u32, l15)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, l16, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 128i64, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l17, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l12, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l17, l4, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l17, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_121f60fea01c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l3 = s_i32_0;
    l4 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_4: {
                s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                s_i32_3 = ops::i32_load(vm, 0, l8, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, 1i32, s_i32_3, host)?;
                l3 = s_i32_0;
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = l0;
    l10 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l11 = s_i32_0;
    vm.memory_copy(0, 0, l11, l9, 40i32, host)?;
    ops::i32_store(vm, 0, l11, 24u32, l10)?;
    l12 = l11;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_f938b4fca2da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = ops::i64_and(s_i64_0, 127i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l5 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l4, host)?;
    l6 = l1;
    l7 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, l6)?;
    ops::i32_store(vm, 0, l8, 4u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l8, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 128i64, host)?;
    l9 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l9, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l9, l3, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_43265a956534(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 28u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = l0;
            l2 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l1)?;
            ops::i32_store8(vm, 0, l5, 4u32, l2)?;
            ops::i32_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = l0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l9 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    l10 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l11, 16u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l7;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l13)?;
            ops::i32_store8(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l24 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l24, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        l25 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l23, l25, host)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l8, l25, l23, host)?;
                                l8 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    l26 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 16u32, l26)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l27, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l29 = l7;
            l30 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l29)?;
            ops::i32_store8(vm, 0, l32, 4u32, l30)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    l36 = s_i32_0;
    l37 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l37, l36) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
            l38 = s_i32_0;
            'blk_12: {
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l40 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_15: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        l41 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, l41, host)?;
                        'blk_16: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l9, l41, l39, host)?;
                                l9 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l37 = ops::i32_add(l37, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l42 = l7;
    l43 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l44 = s_i32_0;
    vm.memory_copy(0, 0, l44, l42, 40i32, host)?;
    ops::i32_store8(vm, 0, l44, 28u32, l43)?;
    l45 = l44;
    l46 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l47 = s_i32_0;
    vm.memory_copy(0, 0, l47, l45, 40i32, host)?;
    ops::i32_store(vm, 0, l47, 32u32, l46)?;
    l48 = l47;
    l49 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l50 = s_i32_0;
    vm.memory_copy(0, 0, l50, l48, 40i32, host)?;
    ops::i32_store(vm, 0, l50, 36u32, l49)?;
    l7 = l50;
    l51 = l7;
    l52 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
    l54 = l53;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, l51)?;
    ops::i32_store8(vm, 0, l55, 4u32, l52)?;
    ops::i32_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_9c810eee425c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_mul(l4, 4i32)), 0u32)?;
            l5 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l6 = 1i32;
                        return Ok(l6);
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = 0i32;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_b4b3b46d0b79(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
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
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 4i64, host)?;
    'blk_3: {
        if ops::i64_lt_u(s_i64_0, l2) != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    l12 = l11;
                    l13 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l10)?;
                    ops::i32_store(vm, 0, l14, 4u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            l16 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l17 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l21 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
    l22 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, l2)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l22, host)?;
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l23, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l24 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l21, host)?;
                    l25 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l22, 1i64, host)?;
                    l26 = s_i64_0;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l23, s_i32_1, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l22, 1i64, host)?;
                    l29 = s_i64_0;
                    'blk_11: {
                        if ops::i64_ge_u(l29, l2) != 0 {
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            l32 = l31;
                            l33 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store8(vm, 0, l34, 0u32, l30)?;
                            ops::i32_store(vm, 0, l34, 4u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            return Ok(l35);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l29, host)?;
                    l36 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l36, s_i32_1, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l22, 2i64, host)?;
                            l37 = s_i64_0;
                            'blk_13: {
                                if ops::i64_ge_u(l37, l2) != 0 {
                                    l38 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                    l40 = l39;
                                    l41 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store8(vm, 0, l42, 0u32, l38)?;
                                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                    l43 = l42;
                                    return Ok(l43);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l37, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l21, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l37, 1i64, host)?;
                            l22 = s_i64_0;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l21, l36, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, 1i64, host)?;
                            l22 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l23, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l22, 1i64, host)?;
                            l44 = s_i64_0;
                            'blk_15: {
                                if ops::i64_ge_u(l44, l2) != 0 {
                                    l45 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                    l47 = l46;
                                    l48 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l49 = s_i32_0;
                                    ops::i32_store8(vm, 0, l49, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                    l50 = l49;
                                    return Ok(l50);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l44, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l21, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                            l22 = s_i64_0;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l21, l23, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l22, 1i64, host)?;
                            l22 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l51 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l53 = l52;
    l54 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store8(vm, 0, l55, 0u32, l51)?;
    ops::i32_store(vm, 0, l55, 4u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_9f754ca98675(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                    'blk_6: {
                        if ops::i64_gt_u(l3, l1) != 0 {
                            l5 = 0i32;
                            return Ok(l5);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                            l6 = ops::i64_eq(s_i64_0, l1);
                            return Ok(l6);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l7 = 0i32;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_5c4e73a84e67(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l3, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l3, s_i32_1);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l4 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l4, 0i32) != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 1i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 2i64, host)?;
                    l6 = s_i64_0;
                    'blk_10: {
                        if ops::i64_gt_u(l6, l1) != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eq(l7, l4) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                            l9 = ops::i64_eq(s_i64_0, l1);
                            return Ok(l9);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                            l6 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_acbceb30d06c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l4 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                    'blk_6: {
                        if ops::i64_gt_u(l3, l1) != 0 {
                            l5 = 0i32;
                            return Ok(l5);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                            l6 = ops::i64_eq(s_i64_0, l1);
                            return Ok(l6);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    l7 = 0i32;
                                    return Ok(l7);
                                } else {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l3, 1i64, host)?;
                                    l3 = s_i64_0;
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
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_1a861617b80f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 1114112i64, host)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l2, host)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l8 = 0i32;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_afdd31fc98f5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 2i64, host)?;
                    l4 = s_i64_0;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l5, l3) != 0 {
                            l6 = l4;
                            return Ok(l6);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = l2;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_d84b70c361e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, 2i64, host)?;
                    l5 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_6: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                    'blk_7: {
                                        if ops::i64_eq(l4, 0i64) != 0 {
                                            l7 = l5;
                                            return Ok(l7);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, 1i64, host)?;
                    l5 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = l3;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_3918e2ff3277(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                    l8 = s_i64_0;
                    'blk_4: {
                        if ops::i64_lt_u(l8, l3) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l8, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 2i64, host)?;
                                    s_i32_0 = ops::i64_lt_u(s_i64_0, l3);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 2i64, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_2, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 3i64, host)?;
                                    l5 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
                                    'blk_7: {
                                        if ops::i32_eq(s_i32_0, l1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l9, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l8, 1i64, host)?;
                                    l5 = s_i64_0;
                                }
                            }
                        } else {
                            l5 = l8;
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l7, s_i32_1) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                            l10 = s_i64_0;
                            'blk_9: {
                                if ops::i64_lt_u(l10, l3) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                                    l5 = s_i64_0;
                                } else {
                                    l5 = l10;
                                }
                            }
                        } else {
                            'blk_10: {
                                if ops::i32_eq(l7, l1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_11: {
                                        if l2 != 0 {
                                            'blk_12: {
                                                if ops::i64_eq(l5, 0i64) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                    'blk_13: {
                                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l7, s_i32_1);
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
                            l11 = s_i32_0;
                            'blk_14: {
                                if l11 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, s_i32_1, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l6, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                            l5 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_cb5a63e9d825(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ge_u(l1, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l1, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l1, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(l1, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_5: {
                                if ops::i32_eq(l1, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_6: {
                                        if ops::i32_eq(l1, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l1, s_i32_1);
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
    'blk_7: {
        if l2 != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l0, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
    l8 = ops::i32_eqz(s_i32_0);
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_c25dbffb2ef2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l9 = s_i32_0;
    l10 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l12, s_i32_1);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l11, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 1i64, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 1i64, host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, s_i64_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 2i64, host)?;
                            l10 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 1i64, host)?;
                            l10 = s_i64_0;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            l13 = s_i32_1;
                            l14 = l11;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            l15 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l16 = s_i32_1;
                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                            ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l16, 16u32, l13)?;
                            ops::i32_store(vm, 0, l16, 20u32, l14)?;
                            ops::i32_store(vm, 0, l16, 24u32, l15)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l8, l16, l2, host)?;
                            l17 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l18 = l17;
                                    return Ok(l18);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, s_i32_0, 0i64, host)?;
                            l19 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l9, s_i32_1, host)?;
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l11, host)?;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 1i64, host)?;
                            l10 = s_i64_0;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l11, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l10, 1i64, host)?;
                            l10 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l20 = l8;
    l21 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l9, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l20)?;
    ops::i32_store8(vm, 0, l23, 4u32, l21)?;
    ops::i32_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_1372177465dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l15 = l12;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l15)?;
            ops::i32_store8(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l21, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l12;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l22)?;
            ops::i32_store8(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, l5, host)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l12, l21, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    l31 = l12;
    l32 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l3, l4, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l31)?;
    ops::i32_store8(vm, 0, l34, 4u32, l32)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_d0e86ee6d6b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, 0i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l9, 64i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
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
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l9)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l23, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l23, s_i32_1);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                    l24 = s_i64_0;
                    'blk_6: {
                        if ops::i64_lt_u(l24, l9) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1, l24, host)?;
                            l25 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l25, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l24, 1i64, host)?;
                            l21 = s_i64_0;
                        } else {
                            l19 = l23;
                            l20 = 1i32;
                            l21 = l24;
                        }
                    }
                    'blk_7: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                } else {
                    'blk_8: {
                        if l12 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_9: {
                                if l14 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l17;
                                }
                            }
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            'blk_11: {
                                if l12 != 0 {
                                    s_i32_0 = l13;
                                } else {
                                    'blk_12: {
                                        if l14 != 0 {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                        } else {
                                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                        }
                                    }
                                }
                            }
                            l26 = s_i32_0;
                            'blk_13: {
                                if ops::i32_eq(l23, l26) != 0 {
                                    l12 = 0i32;
                                    l14 = 0i32;
                                    l15 = 0i32;
                                    l16 = 0i32;
                                    l17 = 0i32;
                                    l18 = 0i32;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                    l19 = l23;
                                    l20 = 1i32;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                    l21 = s_i64_0;
                                } else {
                                    'blk_14: {
                                        if ops::i32_eqz(l17) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_15: {
                                                if ops::i32_eqz(l20) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                    'blk_16: {
                                                        if ops::i32_ne(l19, s_i32_1) != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_ne(l19, s_i32_1);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    l27 = s_i32_0;
                                    'blk_17: {
                                        if l12 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_18: {
                                                if l14 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eqz(l18);
                                                }
                                            }
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            'blk_20: {
                                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l22, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = l27;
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
                                    l28 = s_i32_0;
                                    l29 = 0i32;
                                    'blk_22: {
                                        if l28 != 0 {
                                            'blk_23: {
                                                if l14 != 0 {
                                                    'blk_24: {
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
                                            l30 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l11, l22, l2, l26, l30, host)?;
                                            l31 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    l32 = l31;
                                                    return Ok(l32);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_26: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                                    'blk_27: {
                                                        if l14 != 0 {
                                                            l16 = 1i32;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l19 = s_i32_0;
                                                    l20 = 1i32;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                    l21 = s_i64_0;
                                                    l29 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_28: {
                                        if ops::i32_eqz(l29) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                            'blk_29: {
                                                if l14 != 0 {
                                                    l16 = 1i32;
                                                } else {
                                                }
                                            }
                                            l19 = l23;
                                            l20 = 1i32;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                            l21 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                            'blk_30: {
                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l23, s_i32_1);
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    l12 = 1i32;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                    l13 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                    l19 = l23;
                                    l20 = 1i32;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                    l21 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                    'blk_32: {
                                        if ops::i32_eq(l23, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l23, s_i32_1);
                                        }
                                    }
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            l12 = 1i32;
                                            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                            l13 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                            l19 = l23;
                                            l20 = 1i32;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                            l21 = s_i64_0;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                            'blk_34: {
                                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                                    l14 = 1i32;
                                                    l15 = 0i32;
                                                    l16 = 0i32;
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                    s_i32_3 = vm.get_mapped_i32(g_map, 3usize)?;
                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 13usize, l1, s_i64_1, l9, s_i32_3, host)?;
                                                    l33 = s_i64_0;
                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l1, s_i64_1, l8, host)?;
                                                    l34 = s_i32_0;
                                                    'blk_35: {
                                                        if ops::i64_lt_u(l33, l9) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l34, host)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                            'blk_36: {
                                                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 2i64, host)?;
                                                                    s_i32_0 = ops::i64_lt_u(s_i64_0, l33);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_37: {
                                                        if s_i32_0 != 0 {
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l34, host)?;
                                                            l15 = 1i32;
                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                            l19 = s_i32_0;
                                                            l20 = 1i32;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 2i64, host)?;
                                                            l21 = s_i64_0;
                                                        } else {
                                                            'blk_38: {
                                                                if ops::i64_lt_u(l33, l9) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l34, host)?;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_39: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 2i64, host)?;
                                                                    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 16usize, l1, s_i64_1, l33, l9, host)?;
                                                                    l35 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                                                                    'blk_40: {
                                                                        if ops::i64_lt_u(s_i64_0, l33) != 0 {
                                                                            s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                            s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                                                                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l1, s_i64_2, s_i64_3, host)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                                                            l15 = 1i32;
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                                                            l19 = s_i32_0;
                                                                            l20 = 1i32;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                                                                            l21 = s_i64_0;
                                                                        } else {
                                                                            l19 = l23;
                                                                            l20 = 1i32;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                            l21 = s_i64_0;
                                                                        }
                                                                    }
                                                                } else {
                                                                    l19 = l23;
                                                                    l20 = 1i32;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                    l21 = s_i64_0;
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                    'blk_41: {
                                                        if ops::i32_eq(l23, s_i32_1) != 0 {
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l1, s_i64_1, l8, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                                            l36 = s_i32_0;
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 2i64, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l1, s_i64_1, l8, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                                            l37 = s_i32_0;
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 3i64, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l1, s_i64_1, l8, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                                            l38 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                            'blk_42: {
                                                                if ops::i32_eq(l36, s_i32_1) != 0 {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                    s_i32_0 = ops::i32_eq(l37, s_i32_1);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_43: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l17 = 1i32;
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                    'blk_44: {
                                                                        if ops::i32_eq(l36, s_i32_1) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                            'blk_45: {
                                                                                if ops::i32_eq(l36, s_i32_1) != 0 {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                                    'blk_46: {
                                                                                        if ops::i32_eq(l37, s_i32_1) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                                            'blk_47: {
                                                                                                if ops::i32_eq(l37, s_i32_1) != 0 {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                                                    s_i32_0 = ops::i32_eq(l38, s_i32_1);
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
                                                                    'blk_48: {
                                                                        if ops::i32_eqz(l18) != 0 {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                            s_i32_0 = ops::i32_eq(l36, s_i32_1);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_49: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 4usize)?;
                                                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
                                                                            s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 13usize, l1, s_i64_1, l9, s_i32_3, host)?;
                                                                            l39 = s_i64_0;
                                                                            'blk_50: {
                                                                                if ops::i64_lt_u(l39, l9) != 0 {
                                                                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 2i64, host)?;
                                                                                    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 16usize, l1, s_i64_1, l39, l9, host)?;
                                                                                } else {
                                                                                    s_i64_0 = l9;
                                                                                }
                                                                            }
                                                                            l40 = s_i64_0;
                                                                            'blk_51: {
                                                                                if ops::i64_lt_u(l40, l39) != 0 {
                                                                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                                    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l1, s_i64_2, s_i64_3, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                                                                    s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                                                                    l19 = s_i32_0;
                                                                                    l20 = 1i32;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                                                                                    l21 = s_i64_0;
                                                                                } else {
                                                                                    l19 = l23;
                                                                                    l20 = 1i32;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                                    l21 = s_i64_0;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            l19 = l23;
                                                                            l20 = 1i32;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                            l21 = s_i64_0;
                                                                        }
                                                                    }
                                                                } else {
                                                                    l19 = l23;
                                                                    l20 = 1i32;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                    l21 = s_i64_0;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                            'blk_52: {
                                                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l22, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_53: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l22, host)?;
                                                                    l41 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l2, l41, host)?;
                                                                    'blk_54: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            'blk_55: {
                                                                                if ops::i32_eqz(l20) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_1, host)?;
                                                                                    'blk_56: {
                                                                                        if ops::i32_ne(l19, s_i32_1) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l19, host)?;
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
                                                                    l42 = s_i32_0;
                                                                    l43 = 0i32;
                                                                    'blk_57: {
                                                                        if l42 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l11, l41, host)?;
                                                                            l44 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                                                                            l11 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                                            'blk_58: {
                                                                                if s_i32_0 != 0 {
                                                                                    l45 = l44;
                                                                                    return Ok(l45);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                                            'blk_59: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                                                                                    l46 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l46, host)?;
                                                                                    'blk_60: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l46, host)?;
                                                                                        }
                                                                                    }
                                                                                    'blk_61: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l46, host)?;
                                                                                            'blk_62: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l46, host)?;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    'blk_63: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l2, l41, host)?;
                                                                                            vm.enter_call()?;
                                                                                            let __call_res = Self::f_d0e86ee6d6b8(vm, dispatch, g_map, c_map, l11, l46, s_i32_2, host);
                                                                                            vm.exit_call();
                                                                                            s_i32_0 = __call_res?;
                                                                                            l47 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                                                                                            l11 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                                                            'blk_64: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l48 = l47;
                                                                                                    return Ok(l48);
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                            s_i32_1 = ops::i32_load(vm, 0, l47, 8u32)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l10, s_i32_1, host)?;
                                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                            l19 = s_i32_0;
                                                                                            l20 = 1i32;
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                                            l21 = s_i64_0;
                                                                                            l43 = 1i32;
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                }
                                                                            }
                                                                        } else {
                                                                        }
                                                                    }
                                                                    'blk_65: {
                                                                        if ops::i32_eqz(l43) != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                                                            l19 = l23;
                                                                            l20 = 1i32;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                            l21 = s_i64_0;
                                                                        } else {
                                                                        }
                                                                    }
                                                                } else {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, l22, host)?;
                                                                    l19 = l23;
                                                                    l20 = 1i32;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
                                                                    l21 = s_i64_0;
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
    l49 = l11;
    l50 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l10, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, l49)?;
    ops::i32_store8(vm, 0, l52, 4u32, l50)?;
    ops::i32_store(vm, 0, l52, 8u32, l51)?;
    l53 = l52;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_b52072b004d7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l2;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 8u32)?;
    l4 = l1;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l5 = s_i32_2;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_b52072b004d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b52072b004d7_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d79bda75b63c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l4, 16u32, l3)?;
    l1 = l4;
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
                s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                'blk_4: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                        ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                        l11 = l10;
                        return Ok(l11);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1), host)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
                l12 = s_i32_0;
                l13 = l1;
                s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                l15 = s_i32_0;
                l16 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l16, l15) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
                        l17 = s_i32_0;
                        'blk_7: {
                            l18 = l9;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                            l20 = s_i32_0;
                            l21 = 0i32;
                            'blk_8: {
                                'blk_9: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l21, l20) != 0 {
                                        break 'blk_8;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
                                    l22 = s_i32_0;
                                    'blk_10: {
                                        l23 = l22;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                        l24 = s_i32_2;
                                        ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                                        ops::i32_store(vm, 0, l24, 4u32, 1i32)?;
                                        ops::i32_store(vm, 0, l24, 8u32, 1i32)?;
                                        ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l24, 16u32, l23)?;
                                        s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l24, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, s_i32_1, host)?;
                                    }
                                    l21 = ops::i32_add(l21, 1i32);
                                    continue 'blk_9;
                                    break 'blk_9;
                                }
                            }
                        }
                        l16 = ops::i32_add(l16, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                l1 = s_i32_0;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l25 = l1;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_4c40dae9624c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    l5 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
                l10 = s_i32_0;
                s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l10, host)?;
                l11 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l11, host)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l13 = l12;
                        return Ok(l13);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l12, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l10, host)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l15 = l14;
                        return Ok(l15);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l14, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l18 = l19;
    l20 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, 3i32, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_6;
            }
            l21 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l23 = s_i32_0;
            l24 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l24, l23) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
                    l25 = s_i32_0;
                    'blk_10: {
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l25, 1i32, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, s_i32_1, host)?;
                        l26 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l27 = l26;
                                return Ok(l27);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                        l28 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                        l29 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                        l30 = s_i32_0;
                        l31 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l31, l30) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                                l32 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l18, l32, host)?;
                                    l18 = s_i32_0;
                                }
                                l31 = ops::i32_add(l31, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    }
                    l24 = ops::i32_add(l24, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            l33 = l17;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
            l35 = s_i32_0;
            l36 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l36, l35) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l34, ops::i32_mul(l36, 4i32)), 0u32)?;
                    l37 = s_i32_0;
                    'blk_17: {
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l37, 2i32, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, s_i32_1, host)?;
                        l38 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                        'blk_18: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l39 = l38;
                                return Ok(l39);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                        l40 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                        l41 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                        l42 = s_i32_0;
                        l43 = 0i32;
                        'blk_19: {
                            'blk_20: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l43, l42) != 0 {
                                    break 'blk_19;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l41, ops::i32_mul(l43, 4i32)), 0u32)?;
                                l44 = s_i32_0;
                                'blk_21: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l18, l44, host)?;
                                    l18 = s_i32_0;
                                }
                                l43 = ops::i32_add(l43, 1i32);
                                continue 'blk_20;
                                break 'blk_20;
                            }
                        }
                    }
                    l36 = ops::i32_add(l36, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l45 = s_i32_2;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l45, 0i32, l20, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, s_i32_1, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
            'blk_22: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l50 = s_i32_0;
            l51 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l51, l50) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l49, ops::i32_mul(l51, 4i32)), 0u32)?;
                    l52 = s_i32_0;
                    'blk_25: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l18, l52, host)?;
                        l18 = s_i32_0;
                    }
                    l51 = ops::i32_add(l51, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l20, 1i32, host)?;
            l20 = s_i32_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l53 = l2;
    l54 = 1i32;
    l55 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    l57 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, l53)?;
    ops::i32_store8(vm, 0, l58, 4u32, l54)?;
    ops::i32_store(vm, 0, l58, 8u32, l55)?;
    ops::i32_store(vm, 0, l58, 12u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_cc1ceff12f0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                                                        if l2 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        }
                                                    }
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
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
                                                                    l38 = l36;
                                                                    return Ok(l38);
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
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l39, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l41 = l40;
                    return Ok(l41);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    'blk_21: {
                        if l2 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                            l42 = l39;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l43 = s_i32_2;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l43, 16u32, l42)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l43, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l45 = l44;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                            'blk_24: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l46, 0i64, host)?;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, 1116352i64, 0i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l47 = l44;
                                    return Ok(l47);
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
    l48 = l3;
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
    ops::i32_store(vm, 0, l52, 0u32, l48)?;
    ops::i32_store8(vm, 0, l52, 4u32, l49)?;
    ops::i32_store(vm, 0, l52, 8u32, l51)?;
    l53 = l52;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_686d5b4a0787(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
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
                s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                'blk_6: {
                    if ops::i64_eq(s_i64_0, 0i64) != 0 {
                        s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                        'blk_7: {
                            if ops::i64_gt_u(s_i64_0, 0i64) != 0 {
                                s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                                s_i32_0 = ops::i64_lt_u(s_i64_0, 128i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_8: {
                    if s_i32_0 != 0 {
                        s_i64_1 = ops::i64_load(vm, 0, l8, 0u32)?;
                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_1, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_109312bea7d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_5 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, 1i32, s_i32_3, 0i32, s_i32_5, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l15, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                l16 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, l16, host)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l18 = l2;
                                l19 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l20 = s_i32_0;
                                ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                l21 = l20;
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                l22 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l23 = s_i32_0;
                                ops::i32_store(vm, 0, l23, 0u32, l18)?;
                                ops::i32_store8(vm, 0, l23, 4u32, l19)?;
                                ops::i32_store(vm, 0, l23, 8u32, l21)?;
                                ops::i32_store(vm, 0, l23, 12u32, l22)?;
                                l24 = l23;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l25, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l26 = l2;
                                        l27 = 1i32;
                                        l28 = l25;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l29 = s_i32_0;
                                        ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                        ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                        l30 = l29;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                        l31 = s_i32_0;
                                        ops::i32_store(vm, 0, l31, 0u32, l26)?;
                                        ops::i32_store8(vm, 0, l31, 4u32, l27)?;
                                        ops::i32_store(vm, 0, l31, 8u32, l28)?;
                                        ops::i32_store(vm, 0, l31, 12u32, l30)?;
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
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l33 = l2;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, l33)?;
    ops::i32_store8(vm, 0, l39, 4u32, l34)?;
    ops::i32_store(vm, 0, l39, 8u32, l36)?;
    ops::i32_store(vm, 0, l39, 12u32, l38)?;
    l40 = l39;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_d2ff3bad6aab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, l1, s_i32_2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l16 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l16, host)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l18 = l2;
                                l19 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l20 = s_i32_0;
                                ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                l21 = l20;
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                l22 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l23 = s_i32_0;
                                ops::i32_store(vm, 0, l23, 0u32, l18)?;
                                ops::i32_store8(vm, 0, l23, 4u32, l19)?;
                                ops::i32_store(vm, 0, l23, 8u32, l21)?;
                                ops::i32_store(vm, 0, l23, 12u32, l22)?;
                                l24 = l23;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l26 = l2;
                                        l27 = 1i32;
                                        l28 = l25;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l29 = s_i32_0;
                                        ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                        ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                        l30 = l29;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l31 = s_i32_0;
                                        ops::i32_store(vm, 0, l31, 0u32, l26)?;
                                        ops::i32_store8(vm, 0, l31, 4u32, l27)?;
                                        ops::i32_store(vm, 0, l31, 8u32, l28)?;
                                        ops::i32_store(vm, 0, l31, 12u32, l30)?;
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
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l33 = l2;
    l34 = 1i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, l33)?;
    ops::i32_store8(vm, 0, l39, 4u32, l34)?;
    ops::i32_store(vm, 0, l39, 8u32, l36)?;
    ops::i32_store(vm, 0, l39, 12u32, l38)?;
    l40 = l39;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_2a26b5f18e58(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    l10 = 0i32;
    l11 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l15, 12u32)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                l18 = s_i32_0;
                l19 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l19, l18) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                        l20 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l20, host)?;
                            l8 = s_i32_0;
                        }
                        l19 = ops::i32_add(l19, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l15, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l15, 20u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l15, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l15, 10u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l10 = 1i32;
                    } else {
                    }
                }
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l0, host)?;
    l21 = s_i32_0;
    l22 = l2;
    l23 = 0i32;
    l24 = 1i32;
    l25 = l10;
    l26 = 1i32;
    l27 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l28 = s_i32_0;
    l29 = l0;
    l30 = l1;
    l31 = l8;
    l32 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    l34 = s_i32_0;
    l35 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l38 = s_i32_0;
    ops::i32_store8(vm, 0, l38, 0u32, l22)?;
    ops::i32_store8(vm, 0, l38, 1u32, l23)?;
    ops::i32_store8(vm, 0, l38, 2u32, l24)?;
    ops::i32_store8(vm, 0, l38, 3u32, l25)?;
    ops::i32_store8(vm, 0, l38, 4u32, l26)?;
    ops::i32_store8(vm, 0, l38, 5u32, l27)?;
    ops::i32_store(vm, 0, l38, 8u32, l28)?;
    ops::i32_store(vm, 0, l38, 12u32, l29)?;
    ops::i32_store(vm, 0, l38, 16u32, l30)?;
    ops::i32_store(vm, 0, l38, 20u32, l31)?;
    ops::i32_store(vm, 0, l38, 24u32, l32)?;
    ops::i32_store(vm, 0, l38, 28u32, l33)?;
    ops::i32_store(vm, 0, l38, 32u32, l34)?;
    ops::i32_store(vm, 0, l38, 36u32, l35)?;
    ops::i32_store(vm, 0, l38, 40u32, l37)?;
    l39 = l38;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_6796824a9b47(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            l5 = 0i32;
            l6 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l6)?;
            ops::i32_store(vm, 0, l10, 12u32, l7)?;
            ops::i32_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l1, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l12;
            l15 = 2i32;
            l16 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l14)?;
            ops::i32_store8(vm, 0, l19, 4u32, l15)?;
            ops::i32_store(vm, 0, l19, 8u32, l16)?;
            ops::i32_store(vm, 0, l19, 12u32, l17)?;
            ops::i32_store(vm, 0, l19, 16u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l21 = l12;
            l22 = 0i32;
            l23 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l21)?;
            ops::i32_store8(vm, 0, l27, 4u32, l22)?;
            ops::i32_store(vm, 0, l27, 8u32, l23)?;
            ops::i32_store(vm, 0, l27, 12u32, l24)?;
            ops::i32_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    'blk_4: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l29, 0i64, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l29, 2i64, l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l30 = l12;
            l31 = 0i32;
            l32 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l30)?;
            ops::i32_store8(vm, 0, l36, 4u32, l31)?;
            ops::i32_store(vm, 0, l36, 8u32, l32)?;
            ops::i32_store(vm, 0, l36, 12u32, l33)?;
            ops::i32_store(vm, 0, l36, 16u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l29, 1i64, l3, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l38, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l12, l38, l2, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l41 = l12;
            vm.deduct_1(host)?;
            l42 = 2i32;
            l43 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l41)?;
            ops::i32_store8(vm, 0, l46, 4u32, l42)?;
            ops::i32_store(vm, 0, l46, 8u32, l43)?;
            ops::i32_store(vm, 0, l46, 12u32, l44)?;
            ops::i32_store(vm, 0, l46, 16u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l48 = l12;
            l49 = 0i32;
            l50 = l3;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l48)?;
            ops::i32_store8(vm, 0, l54, 4u32, l49)?;
            ops::i32_store(vm, 0, l54, 8u32, l50)?;
            ops::i32_store(vm, 0, l54, 12u32, l51)?;
            ops::i32_store(vm, 0, l54, 16u32, l53)?;
            l55 = l54;
            return Ok(l55);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
    l56 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l56, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
    'blk_9: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l57, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l12, l1, host)?;
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l59 = l12;
                    l60 = 2i32;
                    l61 = l3;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l58, 12u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l59)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l60)?;
                    ops::i32_store(vm, 0, l64, 8u32, l61)?;
                    ops::i32_store(vm, 0, l64, 12u32, l62)?;
                    ops::i32_store(vm, 0, l64, 16u32, l63)?;
                    l65 = l64;
                    return Ok(l65);
                } else {
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l58, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l38, 1i32, s_i32_2, l56, host)?;
            l56 = s_i32_0;
        } else {
        }
    }
    l66 = l12;
    l67 = 1i32;
    l68 = l38;
    l69 = l39;
    l70 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, l66)?;
    ops::i32_store8(vm, 0, l71, 4u32, l67)?;
    ops::i32_store(vm, 0, l71, 8u32, l68)?;
    ops::i32_store(vm, 0, l71, 12u32, l69)?;
    ops::i32_store(vm, 0, l71, 16u32, l70)?;
    l72 = l71;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_403a6f8df427(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l4;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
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
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l14 = l4;
            l15 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l14)?;
            ops::i32_store8(vm, 0, l20, 4u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 8i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
            l30 = s_i32_0;
            'blk_5: {
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l30, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, s_i32_1, 0i32, l3, 1i32, s_i32_5, host)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l32 = l4;
                        l33 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                        ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                        l35 = l34;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                        l36 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, l32)?;
                        ops::i32_store8(vm, 0, l37, 4u32, l33)?;
                        ops::i32_store(vm, 0, l37, 8u32, l35)?;
                        ops::i32_store(vm, 0, l37, 12u32, l36)?;
                        l38 = l37;
                        return Ok(l38);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l44, l2, host)?;
                            l45 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l46 = l4;
                                    l47 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                    l49 = l48;
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 16u32)?;
                                    l50 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i32_store(vm, 0, l51, 0u32, l46)?;
                                    ops::i32_store8(vm, 0, l51, 4u32, l47)?;
                                    ops::i32_store(vm, 0, l51, 8u32, l49)?;
                                    ops::i32_store(vm, 0, l51, 12u32, l50)?;
                                    l52 = l51;
                                    return Ok(l52);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 12u32)?;
                                    l54 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l45, 16u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l53, l54, l55, 0i32, 1i32, host)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                                            l57 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                                            l58 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                            l59 = s_i32_0;
                                            l60 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l60, l59) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l58, ops::i32_mul(l60, 4i32)), 0u32)?;
                                                    l61 = s_i32_0;
                                                    'blk_15: {
                                                        s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                                        l62 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l24, l62, host)?;
                                                        'blk_16: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l24, l62, host)?;
                                                                l24 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, l61, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l60 = ops::i32_add(l60, 1i32);
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_17: {
                                        if l2 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l53, l54, l55, 1i32, 1i32, host)?;
                                            l63 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                            'blk_18: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                                    l64 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                                                    l65 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                    l66 = s_i32_0;
                                                    l67 = 0i32;
                                                    'blk_19: {
                                                        'blk_20: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l67, l66) != 0 {
                                                                break 'blk_19;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l65, ops::i32_mul(l67, 4i32)), 0u32)?;
                                                            l68 = s_i32_0;
                                                            'blk_21: {
                                                                s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                                                l69 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l25, l69, host)?;
                                                                'blk_22: {
                                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l25, l69, host)?;
                                                                        l25 = s_i32_0;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l23, l68, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                            }
                                                            l67 = ops::i32_add(l67, 1i32);
                                                            continue 'blk_20;
                                                            break 'blk_20;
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
                        l42 = ops::i32_add(l42, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 2i64, host)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l22, host)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
    'blk_23: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l5, l1, 0i32, l71, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l70, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l23, host)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
    'blk_24: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l5, l1, 1i32, l72, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l70, s_i32_1, host)?;
        } else {
        }
    }
    l73 = l4;
    l74 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l70, host)?;
    l75 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, l73)?;
    ops::i32_store8(vm, 0, l78, 4u32, l74)?;
    ops::i32_store(vm, 0, l78, 8u32, l75)?;
    ops::i32_store(vm, 0, l78, 12u32, l77)?;
    l79 = l78;
    return Ok(l79);
    }

    #[inline(never)]
    pub fn f_c75df1c0d355(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store8(vm, 0, l11, 5u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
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
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_3 = ops::i32_load(vm, 0, l17, 0u32)?;
                s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_3, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, s_i32_1, 1i32, s_i32_3, 0i32, l2, host)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l19 = l3;
                        l20 = 0i32;
                        l21 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l22 = s_i32_0;
                        ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                        ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                        l23 = l22;
                        s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                        l24 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l25 = s_i32_0;
                        ops::i32_store(vm, 0, l25, 0u32, l19)?;
                        ops::i32_store8(vm, 0, l25, 4u32, l20)?;
                        ops::i32_store8(vm, 0, l25, 5u32, l21)?;
                        ops::i32_store(vm, 0, l25, 8u32, l23)?;
                        ops::i32_store(vm, 0, l25, 12u32, l24)?;
                        l26 = l25;
                        return Ok(l26);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                l29 = s_i32_0;
                l30 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l30, l29) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                        l31 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l3, l32, host)?;
                                    l33 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                                    l3 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l34 = l3;
                                            l35 = 0i32;
                                            l36 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l37 = s_i32_0;
                                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                                            l38 = l37;
                                            s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store(vm, 0, l40, 0u32, l34)?;
                                            ops::i32_store8(vm, 0, l40, 4u32, l35)?;
                                            ops::i32_store8(vm, 0, l40, 5u32, l36)?;
                                            ops::i32_store(vm, 0, l40, 8u32, l38)?;
                                            ops::i32_store(vm, 0, l40, 12u32, l39)?;
                                            l41 = l40;
                                            return Ok(l41);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                            l42 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l42, 0i64, host)?;
                                            l43 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                                                    s_i32_0 = ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l44 = l3;
                                                    l45 = 1i32;
                                                    l46 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                                    l47 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l48 = s_i32_0;
                                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                                    l49 = l48;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store(vm, 0, l50, 0u32, l44)?;
                                                    ops::i32_store8(vm, 0, l50, 4u32, l45)?;
                                                    ops::i32_store8(vm, 0, l50, 5u32, l46)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, l47)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, l49)?;
                                                    l51 = l50;
                                                    return Ok(l51);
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
                        l30 = ops::i32_add(l30, 1i32);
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
    l52 = l3;
    l53 = 1i32;
    l54 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, l52)?;
    ops::i32_store8(vm, 0, l59, 4u32, l53)?;
    ops::i32_store8(vm, 0, l59, 5u32, l54)?;
    ops::i32_store(vm, 0, l59, 8u32, l56)?;
    ops::i32_store(vm, 0, l59, 12u32, l58)?;
    l60 = l59;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_27a49c9bff83(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l5)?;
            ops::i32_store8(vm, 0, l14, 4u32, l6)?;
            ops::i32_store(vm, 0, l14, 8u32, l8)?;
            ops::i32_store8(vm, 0, l14, 12u32, l9)?;
            ops::i32_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l4;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l20 = s_i32_0;
            l21 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l18)?;
            ops::i32_store8(vm, 0, l26, 4u32, l19)?;
            ops::i32_store(vm, 0, l26, 8u32, l20)?;
            ops::i32_store8(vm, 0, l26, 12u32, l21)?;
            ops::i32_store(vm, 0, l26, 16u32, l23)?;
            ops::i32_store(vm, 0, l26, 20u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = l4;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l28)?;
            ops::i32_store8(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store8(vm, 0, l36, 12u32, l32)?;
            ops::i32_store(vm, 0, l36, 16u32, l33)?;
            ops::i32_store(vm, 0, l36, 20u32, l35)?;
            l37 = l36;
            vm.deduct_1(host)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l4, l16, l2, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = l4;
            l40 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l39)?;
            ops::i32_store8(vm, 0, l47, 4u32, l40)?;
            ops::i32_store(vm, 0, l47, 8u32, l41)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l47, 12u32, l42)?;
            ops::i32_store(vm, 0, l47, 16u32, l44)?;
            ops::i32_store(vm, 0, l47, 20u32, l46)?;
            l48 = l47;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l49 = l4;
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            l53 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l49)?;
            ops::i32_store8(vm, 0, l58, 4u32, l50)?;
            ops::i32_store(vm, 0, l58, 8u32, l52)?;
            ops::i32_store8(vm, 0, l58, 12u32, l53)?;
            ops::i32_store(vm, 0, l58, 16u32, l55)?;
            ops::i32_store(vm, 0, l58, 20u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l60, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l61, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            l62 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l63 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l1, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
                    l4 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l66 = l4;
                            l67 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                            l68 = s_i32_0;
                            l69 = 0i32;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l66)?;
                            ops::i32_store8(vm, 0, l74, 4u32, l67)?;
                            ops::i32_store(vm, 0, l74, 8u32, l68)?;
                            ops::i32_store8(vm, 0, l74, 12u32, l69)?;
                            ops::i32_store(vm, 0, l74, 16u32, l71)?;
                            ops::i32_store(vm, 0, l74, 20u32, l73)?;
                            l75 = l74;
                            return Ok(l75);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l76 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                            'blk_11: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l76, 0i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l62 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_13: {
                        if ops::i32_eqz(l62) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l4, l16, host)?;
                            l77 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l78 = l4;
                                    l79 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l77, 12u32)?;
                                    l80 = s_i32_0;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    l85 = l84;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store(vm, 0, l86, 0u32, l78)?;
                                    ops::i32_store8(vm, 0, l86, 4u32, l79)?;
                                    ops::i32_store(vm, 0, l86, 8u32, l80)?;
                                    ops::i32_store8(vm, 0, l86, 12u32, l81)?;
                                    ops::i32_store(vm, 0, l86, 16u32, l83)?;
                                    ops::i32_store(vm, 0, l86, 20u32, l85)?;
                                    l87 = l86;
                                    return Ok(l87);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                            l63 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l16, l62, l63, l60, host)?;
            l60 = s_i32_0;
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l16, l1, l60, l2, 0i32, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l89 = l4;
            l90 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            l93 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l89)?;
            ops::i32_store8(vm, 0, l98, 4u32, l90)?;
            ops::i32_store(vm, 0, l98, 8u32, l92)?;
            ops::i32_store8(vm, 0, l98, 12u32, l93)?;
            ops::i32_store(vm, 0, l98, 16u32, l95)?;
            ops::i32_store(vm, 0, l98, 20u32, l97)?;
            l99 = l98;
            return Ok(l99);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l100 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
    l101 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
    l102 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
    l103 = s_i32_0;
    l104 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l104, l103) != 0 {
                break 'blk_16;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l102, ops::i32_mul(l104, 4i32)), 0u32)?;
            l105 = s_i32_0;
            'blk_18: {
                'blk_19: {
                    if l2 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l105, 8u32)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_20: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                        l106 = s_i32_0;
                        ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                        ops::i32_store(vm, 0, l106, 4u32, 10i32)?;
                        ops::i32_store(vm, 0, l106, 8u32, 10i32)?;
                        ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                        ops::i64_store(vm, 0, l106, 16u32, 7232614358460819236i64)?;
                        ops::i32_store8(vm, 0, l106, 24u32, 99i32)?;
                        ops::i32_store8(vm, 0, l106, 25u32, 95i32)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l16, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l106, s_i32_1, host)?;
                        l107 = s_i32_0;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l105, 8u32)?;
                        l108 = s_i32_1;
                        l109 = 0i32;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l105, 9u32)?;
                        l110 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l105, 10u32)?;
                        l111 = s_i32_1;
                        l112 = 0i32;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l105, 9u32)?;
                        l113 = s_i32_1;
                        l114 = l1;
                        l115 = l107;
                        l116 = l107;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l117 = s_i32_1;
                        ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                        ops::i32_store(vm, 0, l117, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l117, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l117, 16u32, l116)?;
                        l118 = l117;
                        s_i32_1 = ops::i32_load(vm, 0, l105, 12u32)?;
                        l119 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l105, 16u32)?;
                        l120 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l105, 20u32)?;
                        l121 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l105, 24u32)?;
                        l122 = s_i32_1;
                        l123 = l105;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l124 = s_i32_1;
                        ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                        ops::i32_store(vm, 0, l124, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l124, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l124, 16u32, l123)?;
                        l125 = l124;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l126 = s_i32_1;
                        ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                        ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                        l127 = l126;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                        l128 = s_i32_1;
                        ops::i32_store8(vm, 0, l128, 0u32, l108)?;
                        ops::i32_store8(vm, 0, l128, 1u32, l109)?;
                        ops::i32_store8(vm, 0, l128, 2u32, l110)?;
                        ops::i32_store8(vm, 0, l128, 3u32, l111)?;
                        ops::i32_store8(vm, 0, l128, 4u32, l112)?;
                        ops::i32_store8(vm, 0, l128, 5u32, l113)?;
                        ops::i32_store(vm, 0, l128, 8u32, l114)?;
                        ops::i32_store(vm, 0, l128, 12u32, l115)?;
                        ops::i32_store(vm, 0, l128, 16u32, l118)?;
                        ops::i32_store(vm, 0, l128, 20u32, l119)?;
                        ops::i32_store(vm, 0, l128, 24u32, l120)?;
                        ops::i32_store(vm, 0, l128, 28u32, l121)?;
                        ops::i32_store(vm, 0, l128, 32u32, l122)?;
                        ops::i32_store(vm, 0, l128, 36u32, l125)?;
                        ops::i32_store(vm, 0, l128, 40u32, l127)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l100, l128, host)?;
                    } else {
                    }
                }
            }
            l104 = ops::i32_add(l104, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l129 = l4;
    l130 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    l132 = l131;
    l133 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
    ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
    l135 = l134;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l100, host)?;
    l136 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, l129)?;
    ops::i32_store8(vm, 0, l137, 4u32, l130)?;
    ops::i32_store(vm, 0, l137, 8u32, l132)?;
    ops::i32_store8(vm, 0, l137, 12u32, l133)?;
    ops::i32_store(vm, 0, l137, 16u32, l135)?;
    ops::i32_store(vm, 0, l137, 20u32, l136)?;
    l138 = l137;
    return Ok(l138);
    }

    #[inline(never)]
    pub fn f_e089649e0601(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l5 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l7 = l8;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    l14 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                l19 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                        'blk_5: {
                            if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l19, host)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l19, host)?;
                        l7 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l19, host)?;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 28u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                l22 = s_i32_0;
                l23 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l23, l22) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                        l24 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l24, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l24, host)?;
                            l13 = s_i32_0;
                        }
                        l23 = ops::i32_add(l23, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 20u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_10: {
                    'blk_11: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_10;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_12: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l29, host)?;
                            'blk_13: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l29, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l29, host)?;
                                } else {
                                }
                            }
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_11;
                        break 'blk_11;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_14: {
                    'blk_15: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_14;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_16: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l34, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l34, host)?;
                                    l11 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l34, host)?;
                                } else {
                                }
                            }
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_15;
                        break 'blk_15;
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l35 = 0i64;
    l36 = 0i64;
    'blk_18: {
        'blk_19: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
            'blk_20: {
                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_18;
            }
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l9, l35, host)?;
                    l37 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l35, 1i64, host)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l37, host)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l37, host)?;
                            l5 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l3, s_i32_1, l2, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            'blk_24: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l39 = l3;
                                    l40 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                    l42 = l41;
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                                    l43 = s_i32_0;
                                    l44 = l13;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, l39)?;
                                    ops::i32_store8(vm, 0, l45, 4u32, l40)?;
                                    ops::i32_store(vm, 0, l45, 8u32, l42)?;
                                    ops::i32_store(vm, 0, l45, 12u32, l43)?;
                                    ops::i32_store(vm, 0, l45, 16u32, l44)?;
                                    l46 = l45;
                                    return Ok(l46);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l47 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                            l49 = s_i32_0;
                            l50 = 0i32;
                            'blk_25: {
                                'blk_26: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l50, l49) != 0 {
                                        break 'blk_25;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 4i32)), 0u32)?;
                                    l51 = s_i32_0;
                                    'blk_27: {
                                        l52 = 0i32;
                                        l53 = l1;
                                        s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                                        l54 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                        l55 = s_i32_0;
                                        l56 = 0i32;
                                        'blk_28: {
                                            'blk_29: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l56, l55) != 0 {
                                                    break 'blk_28;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l54, ops::i32_mul(l56, 4i32)), 0u32)?;
                                                l57 = s_i32_0;
                                                'blk_30: {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                                                    s_i32_1 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                                                    'blk_31: {
                                                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l57, 12u32)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l51, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            l52 = 1i32;
                                                            break 'blk_28;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l56 = ops::i32_add(l56, 1i32);
                                                continue 'blk_29;
                                                break 'blk_29;
                                            }
                                        }
                                        'blk_33: {
                                            if ops::i32_eqz(l52) != 0 {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l51, host)?;
                                                s_i32_0 = ops::i32_load(vm, 0, l51, 28u32)?;
                                                l58 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                                                l59 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                                l60 = s_i32_0;
                                                l61 = 0i32;
                                                'blk_34: {
                                                    'blk_35: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_ge_u(l61, l60) != 0 {
                                                            break 'blk_34;
                                                        }
                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l59, ops::i32_mul(l61, 4i32)), 0u32)?;
                                                        l62 = s_i32_0;
                                                        'blk_36: {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l62, host)?;
                                                            l12 = s_i32_0;
                                                        }
                                                        l61 = ops::i32_add(l61, 1i32);
                                                        continue 'blk_35;
                                                        break 'blk_35;
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, l51, 20u32)?;
                                                l63 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                                l64 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                                l65 = s_i32_0;
                                                l66 = 0i32;
                                                'blk_37: {
                                                    'blk_38: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_ge_u(l66, l65) != 0 {
                                                            break 'blk_37;
                                                        }
                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                                                        l67 = s_i32_0;
                                                        'blk_39: {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l67, host)?;
                                                            'blk_40: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l67, host)?;
                                                                    l7 = s_i32_0;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l67, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                        l66 = ops::i32_add(l66, 1i32);
                                                        continue 'blk_38;
                                                        break 'blk_38;
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, l51, 32u32)?;
                                                l68 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                                l69 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                                l70 = s_i32_0;
                                                l71 = 0i32;
                                                'blk_41: {
                                                    'blk_42: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_ge_u(l71, l70) != 0 {
                                                            break 'blk_41;
                                                        }
                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l69, ops::i32_mul(l71, 4i32)), 0u32)?;
                                                        l72 = s_i32_0;
                                                        'blk_43: {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l72, host)?;
                                                            'blk_44: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l72, host)?;
                                                                    l11 = s_i32_0;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l72, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                        l71 = ops::i32_add(l71, 1i32);
                                                        continue 'blk_42;
                                                        break 'blk_42;
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    }
                                    l50 = ops::i32_add(l50, 1i32);
                                    continue 'blk_26;
                                    break 'blk_26;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_45: {
                if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l10, l36, host)?;
                    l73 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l36, 1i64, host)?;
                    l36 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, l73, l2, l12, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
                    'blk_46: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l75 = l3;
                            l76 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            l78 = l77;
                            s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                            l79 = s_i32_0;
                            l80 = l13;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l75)?;
                            ops::i32_store8(vm, 0, l81, 4u32, l76)?;
                            ops::i32_store(vm, 0, l81, 8u32, l78)?;
                            ops::i32_store(vm, 0, l81, 12u32, l79)?;
                            ops::i32_store(vm, 0, l81, 16u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 12u32)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l74, 16u32)?;
                            l83 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l83, host)?;
                            'blk_48: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l83, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l83, host)?;
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l74, 20u32)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                            l86 = s_i32_0;
                            l87 = 0i32;
                            'blk_49: {
                                'blk_50: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l87, l86) != 0 {
                                        break 'blk_49;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l85, ops::i32_mul(l87, 4i32)), 0u32)?;
                                    l88 = s_i32_0;
                                    'blk_51: {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l88, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, l88, 28u32)?;
                                        l89 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
                                        l90 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
                                        l91 = s_i32_0;
                                        l92 = 0i32;
                                        'blk_52: {
                                            'blk_53: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l92, l91) != 0 {
                                                    break 'blk_52;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l90, ops::i32_mul(l92, 4i32)), 0u32)?;
                                                l93 = s_i32_0;
                                                'blk_54: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l93, host)?;
                                                    l12 = s_i32_0;
                                                }
                                                l92 = ops::i32_add(l92, 1i32);
                                                continue 'blk_53;
                                                break 'blk_53;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l88, 20u32)?;
                                        l94 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
                                        l95 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                                        l96 = s_i32_0;
                                        l97 = 0i32;
                                        'blk_55: {
                                            'blk_56: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l97, l96) != 0 {
                                                    break 'blk_55;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l95, ops::i32_mul(l97, 4i32)), 0u32)?;
                                                l98 = s_i32_0;
                                                'blk_57: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l98, host)?;
                                                    'blk_58: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l98, host)?;
                                                            l7 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, l98, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l97 = ops::i32_add(l97, 1i32);
                                                continue 'blk_56;
                                                break 'blk_56;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l88, 32u32)?;
                                        l99 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                                        l100 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
                                        l101 = s_i32_0;
                                        l102 = 0i32;
                                        'blk_59: {
                                            'blk_60: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l102, l101) != 0 {
                                                    break 'blk_59;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l100, ops::i32_mul(l102, 4i32)), 0u32)?;
                                                l103 = s_i32_0;
                                                'blk_61: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l11, l103, host)?;
                                                    'blk_62: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l103, host)?;
                                                            l11 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l103, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l102 = ops::i32_add(l102, 1i32);
                                                continue 'blk_60;
                                                break 'blk_60;
                                            }
                                        }
                                    }
                                    l87 = ops::i32_add(l87, 1i32);
                                    continue 'blk_50;
                                    break 'blk_50;
                                }
                            }
                        }
                    }
                } else {
                }
            }
            continue 'blk_19;
            break 'blk_19;
        }
    }
    l104 = l3;
    l105 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    l106 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
    l108 = l107;
    l109 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, l104)?;
    ops::i32_store8(vm, 0, l110, 4u32, l105)?;
    ops::i32_store(vm, 0, l110, 8u32, l106)?;
    ops::i32_store(vm, 0, l110, 12u32, l108)?;
    ops::i32_store(vm, 0, l110, 16u32, l109)?;
    l111 = l110;
    return Ok(l111);
    }

    #[inline(never)]
    pub fn f_5569f496cc38(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l6, 36u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                l9 = s_i32_0;
                l10 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l10, l9) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                        l11 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 8u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, s_i32_1, host)?;
                                    l1 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l10 = ops::i32_add(l10, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 1i32;
    l13 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l12) != 0 {
                break 'blk_8;
            }
            l12 = 0i32;
            l14 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
                    l18 = s_i32_0;
                    'blk_12: {
                        s_i32_0 = ops::i32_load(vm, 0, l18, 36u32)?;
                        l19 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                        l21 = s_i32_0;
                        l22 = 0i32;
                        'blk_13: {
                            'blk_14: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l22, l21) != 0 {
                                    break 'blk_13;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                                l23 = s_i32_0;
                                'blk_15: {
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 10u32)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l24, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l25 = 0i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l23, 24u32)?;
                                            l26 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            l28 = s_i32_0;
                                            l29 = 0i32;
                                            'blk_18: {
                                                'blk_19: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l29, l28) != 0 {
                                                        break 'blk_18;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                                                    l30 = s_i32_0;
                                                    'blk_20: {
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l30, host)?;
                                                        'blk_21: {
                                                            if s_i32_0 != 0 {
                                                                l25 = 1i32;
                                                                break 'blk_18;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l29 = ops::i32_add(l29, 1i32);
                                                    continue 'blk_19;
                                                    break 'blk_19;
                                                }
                                            }
                                            'blk_22: {
                                                if l25 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l24, host)?;
                                                    l1 = s_i32_0;
                                                    l12 = 1i32;
                                                    l13 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l22 = ops::i32_add(l22, 1i32);
                                continue 'blk_14;
                                break 'blk_14;
                            }
                        }
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l13) != 0 {
            l31 = l0;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l32 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l32, host)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l32, host)?;
    l34 = s_i32_0;
    l35 = 0i64;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l35, l32)) != 0 {
                break 'blk_24;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l33, l35, host)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l35, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                    'blk_27: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                            l37 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 36u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 36u32)?;
                            l39 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                            l41 = s_i32_0;
                            l42 = 0i32;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l42, l41) != 0 {
                                        break 'blk_28;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                                    l43 = s_i32_0;
                                    'blk_30: {
                                        s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                l37 = 1i32;
                                                l44 = l43;
                                                l45 = 1i32;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
                                                l46 = s_i32_1;
                                                vm.memory_copy(0, 0, l46, l44, 32i32, host)?;
                                                ops::i32_store8(vm, 0, l46, 8u32, l45)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l38, l46, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l38, l43, host)?;
                                            }
                                        }
                                    }
                                    l42 = ops::i32_add(l42, 1i32);
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            l47 = l36;
                            l48 = l37;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 44i32, host)?;
                            l49 = s_i32_1;
                            vm.memory_copy(0, 0, l49, l47, 44i32, host)?;
                            ops::i32_store8(vm, 0, l49, 0u32, l48)?;
                            l50 = l49;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l38, host)?;
                            l51 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 44i32, host)?;
                            l52 = s_i32_1;
                            vm.memory_copy(0, 0, l52, l50, 44i32, host)?;
                            ops::i32_store(vm, 0, l52, 36u32, l51)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, l52, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, l36, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 36u32)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
                                    l54 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 36u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                                    l57 = s_i32_0;
                                    l58 = 0i32;
                                    'blk_33: {
                                        'blk_34: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l58, l57) != 0 {
                                                break 'blk_33;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                                            l59 = s_i32_0;
                                            'blk_35: {
                                                s_i32_1 = ops::i32_load(vm, 0, l59, 4u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                                                'blk_36: {
                                                    if s_i32_0 != 0 {
                                                        l60 = l59;
                                                        l61 = 1i32;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 32i32, host)?;
                                                        l62 = s_i32_1;
                                                        vm.memory_copy(0, 0, l62, l60, 32i32, host)?;
                                                        ops::i32_store8(vm, 0, l62, 8u32, l61)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l54, l62, host)?;
                                                    } else {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l53, l59, host)?;
                                                    }
                                                }
                                            }
                                            l58 = ops::i32_add(l58, 1i32);
                                            continue 'blk_34;
                                            break 'blk_34;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                                    'blk_37: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, l36, host)?;
                                        } else {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l35, 1i64, host)?;
                                            l63 = s_i64_0;
                                            'blk_38: {
                                                'blk_39: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l63, l32)) != 0 {
                                                        break 'blk_38;
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l63, host)?;
                                                    l64 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                                                    'blk_40: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                                                            'blk_41: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l36, 12u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_42: {
                                                        if s_i32_0 != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 13usize, l33, l63, 1i32, host)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l64, 36u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l54, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l63, 1i64, host)?;
                                                    l63 = s_i64_0;
                                                    continue 'blk_39;
                                                    break 'blk_39;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                            'blk_43: {
                                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l36, 12u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l36, 16u32)?;
                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l53, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, s_i32_2, 0i32, s_i32_4, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l36, 12u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l36, 16u32)?;
                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l54, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, s_i32_2, 1i32, s_i32_4, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l34, s_i32_1, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l35, 1i64, host)?;
            l35 = s_i64_0;
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l34, host)?;
    l65 = s_i32_0;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_2b2b1eea0594(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 100i32)?;
    l3 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 115i32)?;
    l5 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 0i32;
    l16 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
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
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l21, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l8, s_i32_1, 0i32, l1, 1i32, s_i32_5, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l23 = l8;
                        l24 = 0i32;
                        l25 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                        l26 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, l23)?;
                        ops::i32_store8(vm, 0, l27, 4u32, l24)?;
                        ops::i32_store8(vm, 0, l27, 5u32, l25)?;
                        ops::i32_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        return Ok(l28);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                l31 = s_i32_0;
                l32 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l32, l31) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                        l33 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l34, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l8, l34, host)?;
                                    l35 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                                    l8 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l36 = l8;
                                            l37 = 0i32;
                                            l38 = 0i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store(vm, 0, l40, 0u32, l36)?;
                                            ops::i32_store8(vm, 0, l40, 4u32, l37)?;
                                            ops::i32_store8(vm, 0, l40, 5u32, l38)?;
                                            ops::i32_store(vm, 0, l40, 8u32, l39)?;
                                            l41 = l40;
                                            return Ok(l41);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                            l42 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                            'blk_12: {
                                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l42, 0i64, l1, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                                    'blk_13: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l42, 2i64, l1, host)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l8, l34, host)?;
                                                    l43 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                                                    l8 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                                                    'blk_15: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l44 = l8;
                                                            l45 = 0i32;
                                                            l46 = 0i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                                                            l47 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l48 = s_i32_0;
                                                            ops::i32_store(vm, 0, l48, 0u32, l44)?;
                                                            ops::i32_store8(vm, 0, l48, 4u32, l45)?;
                                                            ops::i32_store8(vm, 0, l48, 5u32, l46)?;
                                                            ops::i32_store(vm, 0, l48, 8u32, l47)?;
                                                            l49 = l48;
                                                            return Ok(l49);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                                                    l50 = s_i32_1;
                                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                    ops::i32_store(vm, 0, l50, 4u32, 13i32)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, 13i32)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                    ops::i64_store(vm, 0, l50, 16u32, 7152953590211110244i64)?;
                                                    ops::i32_store8(vm, 0, l50, 24u32, 115i32)?;
                                                    ops::i32_store8(vm, 0, l50, 25u32, 68i32)?;
                                                    ops::i32_store8(vm, 0, l50, 26u32, 99i32)?;
                                                    ops::i32_store8(vm, 0, l50, 27u32, 116i32)?;
                                                    ops::i32_store8(vm, 0, l50, 28u32, 102i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l50, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l15 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                                                            l51 = s_i32_1;
                                                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                                            ops::i32_store(vm, 0, l51, 4u32, 13i32)?;
                                                            ops::i32_store(vm, 0, l51, 8u32, 13i32)?;
                                                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                                            ops::i64_store(vm, 0, l51, 16u32, 7152953590211112549i64)?;
                                                            ops::i32_store8(vm, 0, l51, 24u32, 115i32)?;
                                                            ops::i32_store8(vm, 0, l51, 25u32, 68i32)?;
                                                            ops::i32_store8(vm, 0, l51, 26u32, 99i32)?;
                                                            ops::i32_store8(vm, 0, l51, 27u32, 116i32)?;
                                                            ops::i32_store8(vm, 0, l51, 28u32, 102i32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l51, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l16 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                    'blk_18: {
                                                        if l15 != 0 {
                                                            s_i32_0 = l16;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            l52 = l8;
                                                            l53 = 1i32;
                                                            l54 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l55 = s_i32_0;
                                                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                                            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                                            l56 = l55;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l57 = s_i32_0;
                                                            ops::i32_store(vm, 0, l57, 0u32, l52)?;
                                                            ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                                                            ops::i32_store8(vm, 0, l57, 5u32, l54)?;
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
                        }
                        vm.deduct_1(host)?;
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l59 = l8;
    l60 = 1i32;
    'blk_20: {
        if l15 != 0 {
            s_i32_0 = l16;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l61 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    l63 = l62;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, l59)?;
    ops::i32_store8(vm, 0, l64, 4u32, l60)?;
    ops::i32_store8(vm, 0, l64, 5u32, l61)?;
    ops::i32_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_c982cb942974(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 0i32;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            l14 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    l17 = 1i32;
    s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_6429c4f3319b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 2i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l3, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_3967f583723c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 1i64) != 0 {
            s_i32_2 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l3 = s_i32_0;
    return Ok(l3);
    }

}
