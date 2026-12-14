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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_13`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_d772b7617cf4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store8(vm, 0, l7, 1u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = 1i32;
    l12 = 58i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l13 = s_i32_1;
    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
    ops::i32_store8(vm, 0, l13, 1u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l13, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l14);
        } else {
        }
    }
    l15 = l0;
    l16 = ops::i64_add(l1, 1i64);
    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l17 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l15, l16, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
            ops::i32_store8(vm, 0, l19, 1u32, l18)?;
            s_i32_0 = l19;
        } else {
            l20 = 0i32;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
            ops::i32_store8(vm, 0, l22, 1u32, l21)?;
            s_i32_0 = l22;
        }
    }
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 1u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, 32i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, 13i32, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l24, 10i32, host)?;
                        }
                    }
                }
            }
        }
    }
    l25 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_7d23ff785406(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 64i64, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, 58i32, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = ops::i64_add(l1, 1i64);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l4)) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store8(vm, 0, l10, 1u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l13, 1u32, l12)?;
                    s_i32_0 = l13;
                }
            }
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 1u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = 10i32;
                }
            }
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 13i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    l17 = l0;
                    l18 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l19 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i32_store8(vm, 0, l21, 1u32, l20)?;
                            s_i32_0 = l21;
                        } else {
                            l22 = 0i32;
                            l23 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                            ops::i32_store8(vm, 0, l24, 1u32, l23)?;
                            s_i32_0 = l24;
                        }
                    }
                    l25 = 1i32;
                    l26 = 10i32;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l27 = s_i32_1;
                    ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l27, 1u32, l26)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l27, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l5 = ops::i64_add(l5, 1i64);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, 10i32, host)?;
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 10i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, 10i32, host)?;
                    break 'blk_1;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, 97i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l16, 122i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, ops::i32_and(ops::i32_sub(l16, 32i32), 255i32), host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, 65i32, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l16, 90i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 32i32, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 46i32, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 47i32, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 58i32, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_16: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l16, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, 59i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, 46i32, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, 48i32, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l16, 57i32, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l16, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, s_i32_1, host)?;
                                        } else {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l16, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, s_i32_1, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l28 = s_i32_0;
    l29 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_2f601ea428cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store8(vm, 0, l7, 1u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 1u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 32i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 13i32, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 10i32, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 46i32, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 59i32, host)?;
                                            'blk_7: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 125i32, host)?;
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
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, 58i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l13 = l0;
                            l14 = ops::i64_add(l1, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                            'blk_10: {
                                if ops::i64_lt_u(l14, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l15 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l13, l14, host)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l17 = s_i32_0;
                                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                                    ops::i32_store8(vm, 0, l17, 1u32, l16)?;
                                    s_i32_0 = l17;
                                } else {
                                    l18 = 0i32;
                                    l19 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l20 = s_i32_0;
                                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                                    ops::i32_store8(vm, 0, l20, 1u32, l19)?;
                                    s_i32_0 = l20;
                                }
                            }
                            l21 = 1i32;
                            l22 = 58i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l23 = s_i32_1;
                            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                            ops::i32_store8(vm, 0, l23, 1u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l23, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_ea1a2a43c4f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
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
    let mut l119: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if l1 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 4i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 0i64;
    l12 = 1i32;
    l13 = 1i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l9)) != 0 {
                break 'blk_3;
            }
            l14 = l0;
            l15 = l11;
            s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l14, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 1u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l21, 1u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            l23 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l24 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 1u32)?;
                    l25 = s_i32_0;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
                    ops::i32_store8(vm, 0, l27, 1u32, l25)?;
                    ops::i32_store8(vm, 0, l27, 2u32, l26)?;
                    s_i32_0 = l27;
                } else {
                    l28 = 0i32;
                    l29 = 0i32;
                    l30 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 1u32, l29)?;
                    ops::i32_store8(vm, 0, l31, 2u32, l30)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 2u32)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
                    ops::i32_store(vm, 0, l37, 4u32, l35)?;
                    ops::i32_store8(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l38);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 1u32)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 13i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l11 = ops::i64_add(l11, 1i64);
                    l40 = l0;
                    l41 = l11;
                    s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                    'blk_9: {
                        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l42 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l40, l41, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l43)?;
                            s_i32_0 = l44;
                        } else {
                            l45 = 0i32;
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l47, 1u32, l46)?;
                            s_i32_0 = l47;
                        }
                    }
                    l48 = 1i32;
                    l49 = 10i32;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l50, 1u32, l49)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l50, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l11 = ops::i64_add(l11, 1i64);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 10i32, host)?;
                    l12 = 1i32;
                    l13 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 10i32, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l11 = ops::i64_add(l11, 1i64);
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 10i32, host)?;
                            l12 = 1i32;
                            l13 = 1i32;
                        } else {
                            'blk_12: {
                                if l12 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l11, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l11, host)?;
                                    l51 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l51, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l51, 8u32)?;
                                    l11 = s_i64_0;
                                    l12 = 1i32;
                                    l13 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 32i32, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            l11 = ops::i64_add(l11, 1i64);
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 32i32, host)?;
                                            l13 = 1i32;
                                        } else {
                                            l12 = 0i32;
                                            'blk_15: {
                                                if l13 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 98i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 66i32, host)?;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l52 = l0;
                                                            l53 = ops::i64_add(l11, 1i64);
                                                            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                                                            'blk_18: {
                                                                if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l54 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l52, l53, host)?;
                                                                    l55 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l56 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                                                                    ops::i32_store8(vm, 0, l56, 1u32, l55)?;
                                                                    s_i32_0 = l56;
                                                                } else {
                                                                    l57 = 0i32;
                                                                    l58 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l59 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                                                    ops::i32_store8(vm, 0, l59, 1u32, l58)?;
                                                                    s_i32_0 = l59;
                                                                }
                                                            }
                                                            l60 = 1i32;
                                                            l61 = 34i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l62 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                                                            ops::i32_store8(vm, 0, l62, 1u32, l61)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l62, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_19: {
                                                if s_i32_0 != 0 {
                                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                                                    l63 = s_i32_3;
                                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                                    ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l63, 16u32, 66i32)?;
                                                    ops::i32_store8(vm, 0, l63, 17u32, 34i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l11, 2i64), 0i32, l63, host)?;
                                                    l64 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                                                    'blk_20: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l65 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l66 = s_i32_0;
                                                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                                            l67 = l66;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 8u32)?;
                                                            l68 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l69 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l69, 0u32, l65)?;
                                                            ops::i32_store(vm, 0, l69, 4u32, l67)?;
                                                            ops::i32_store8(vm, 0, l69, 8u32, l68)?;
                                                            l70 = l69;
                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                            vm.deduct_1(host)?;
                                                            return Ok(l70);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                    l71 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l71, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l71, 8u32)?;
                                                    l11 = s_i64_0;
                                                    l13 = 0i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 34i32, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            'blk_22: {
                                                                if ops::i32_eqz(l13) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_eqz(l1);
                                                                }
                                                            }
                                                            'blk_23: {
                                                                if s_i32_0 != 0 {
                                                                    l72 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l73 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                                                    l74 = l73;
                                                                    l75 = 6i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l76 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l76, 0u32, l72)?;
                                                                    ops::i32_store(vm, 0, l76, 4u32, l74)?;
                                                                    ops::i32_store8(vm, 0, l76, 8u32, l75)?;
                                                                    l77 = l76;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l77);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                                                            l78 = s_i32_3;
                                                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                                            ops::i32_store(vm, 0, l78, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l78, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store8(vm, 0, l78, 16u32, 34i32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l11, 1i64), 1i32, l78, host)?;
                                                            l79 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                                                            'blk_24: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l80 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l81 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                                                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                                                    l82 = l81;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 8u32)?;
                                                                    l83 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l84 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l84, 0u32, l80)?;
                                                                    ops::i32_store(vm, 0, l84, 4u32, l82)?;
                                                                    ops::i32_store8(vm, 0, l84, 8u32, l83)?;
                                                                    l85 = l84;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l85);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                                                            l86 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l86, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l86, 8u32)?;
                                                            l11 = s_i64_0;
                                                            l13 = 0i32;
                                                        } else {
                                                            l11 = ops::i64_add(l11, 1i64);
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 59i32, host)?;
                                                            'blk_25: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 46i32, host)?;
                                                                }
                                                            }
                                                            'blk_26: {
                                                                if s_i32_0 != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 46i32, host)?;
                                                                    l13 = 1i32;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 125i32, host)?;
                                                                    'blk_27: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
                                                                            l87 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                                                            ops::i32_store(vm, 0, l87, 4u32, 2i32)?;
                                                                            ops::i32_store(vm, 0, l87, 8u32, 2i32)?;
                                                                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                                                            ops::i32_store8(vm, 0, l87, 16u32, 58i32)?;
                                                                            ops::i32_store8(vm, 0, l87, 17u32, 58i32)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l87, host)?;
                                                                            l13 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 58i32, host)?;
                                                                            'blk_28: {
                                                                                if s_i32_0 != 0 {
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 58i32, host)?;
                                                                                    l88 = l0;
                                                                                    l89 = l11;
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l88, 4u32)?;
                                                                                    'blk_29: {
                                                                                        if ops::i64_lt_u(l89, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                            l90 = 1i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l88, l89, host)?;
                                                                                            l91 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                            l92 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                                                                                            ops::i32_store8(vm, 0, l92, 1u32, l91)?;
                                                                                            s_i32_0 = l92;
                                                                                        } else {
                                                                                            l93 = 0i32;
                                                                                            l94 = 0i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                            l95 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                                                                                            ops::i32_store8(vm, 0, l95, 1u32, l94)?;
                                                                                            s_i32_0 = l95;
                                                                                        }
                                                                                    }
                                                                                    l96 = s_i32_0;
                                                                                    l97 = l0;
                                                                                    l98 = ops::i64_add(l11, 1i64);
                                                                                    s_i32_1 = ops::i32_load(vm, 0, l97, 4u32)?;
                                                                                    'blk_30: {
                                                                                        if ops::i64_lt_u(l98, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                            l99 = 1i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l97, l98, host)?;
                                                                                            l100 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                            l101 = s_i32_0;
                                                                                            vm.deduct_1(host)?;
                                                                                            ops::i32_store8(vm, 0, l101, 0u32, l99)?;
                                                                                            ops::i32_store8(vm, 0, l101, 1u32, l100)?;
                                                                                            s_i32_0 = l101;
                                                                                        } else {
                                                                                            l102 = 0i32;
                                                                                            l103 = 0i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                            l104 = s_i32_0;
                                                                                            vm.deduct_1(host)?;
                                                                                            ops::i32_store8(vm, 0, l104, 0u32, l102)?;
                                                                                            ops::i32_store8(vm, 0, l104, 1u32, l103)?;
                                                                                            s_i32_0 = l104;
                                                                                        }
                                                                                    }
                                                                                    l105 = s_i32_0;
                                                                                    l106 = l96;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
                                                                                    'blk_31: {
                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                            s_i32_0 = 0i32;
                                                                                        } else {
                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 1u32)?;
                                                                                            l107 = s_i32_0;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l107, 45i32, host)?;
                                                                                            'blk_32: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l108 = l105;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 0u32)?;
                                                                                                    'blk_33: {
                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                            s_i32_0 = 0i32;
                                                                                                        } else {
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 1u32)?;
                                                                                                            l109 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l109, 48i32, host)?;
                                                                                                            'blk_34: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l109, 57i32, host)?;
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
                                                                                    l110 = s_i32_0;
                                                                                    'blk_35: {
                                                                                        if l110 != 0 {
                                                                                            l11 = ops::i64_add(l11, 1i64);
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                                                            l111 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l111, 4u32, 4i32)?;
                                                                                            ops::i32_store(vm, 0, l111, 8u32, 4i32)?;
                                                                                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                                                                            ops::i32_store8(vm, 0, l111, 16u32, 78i32)?;
                                                                                            ops::i32_store8(vm, 0, l111, 17u32, 58i32)?;
                                                                                            ops::i32_store8(vm, 0, l111, 18u32, 77i32)?;
                                                                                            ops::i32_store8(vm, 0, l111, 19u32, 58i32)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, l111, host)?;
                                                                                            l13 = 0i32;
                                                                                        } else {
                                                                                            l13 = 1i32;
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 47i32, host)?;
                                                                                    'blk_36: {
                                                                                        if s_i32_0 != 0 {
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 47i32, host)?;
                                                                                            l13 = 0i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, 63i32, host)?;
                                                                                            'blk_37: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    'blk_38: {
                                                                                                        if ops::i32_eqz(l1) != 0 {
                                                                                                            l112 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                                            l113 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                                                                                            l114 = l113;
                                                                                                            l115 = 6i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                                                            l116 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l116, 0u32, l112)?;
                                                                                                            ops::i32_store(vm, 0, l116, 4u32, l114)?;
                                                                                                            ops::i32_store8(vm, 0, l116, 8u32, l115)?;
                                                                                                            l117 = l116;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            return Ok(l117);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    'blk_39: {
                                                                                                        if ops::i64_lt_u(l11, 2i64) != 0 {
                                                                                                            s_i32_0 = 0i32;
                                                                                                        } else {
                                                                                                            l118 = l0;
                                                                                                            l119 = ops::i64_sub(l11, 2i64);
                                                                                                            s_i32_1 = ops::i32_load(vm, 0, l118, 4u32)?;
                                                                                                            'blk_40: {
                                                                                                                if ops::i64_lt_u(l119, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                                    l120 = 1i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l118, l119, host)?;
                                                                                                                    l121 = s_i32_0;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                                                    l122 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l122, 0u32, l120)?;
                                                                                                                    ops::i32_store8(vm, 0, l122, 1u32, l121)?;
                                                                                                                    s_i32_0 = l122;
                                                                                                                } else {
                                                                                                                    l123 = 0i32;
                                                                                                                    l124 = 0i32;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                                                                    l125 = s_i32_0;
                                                                                                                    ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                                                                                                                    ops::i32_store8(vm, 0, l125, 1u32, l124)?;
                                                                                                                    s_i32_0 = l125;
                                                                                                                }
                                                                                                            }
                                                                                                            l126 = s_i32_0;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                                                                                                            'blk_41: {
                                                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                } else {
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 1u32)?;
                                                                                                                    l127 = s_i32_0;
                                                                                                                    vm.deduct_1(host)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l127, host)?;
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    l128 = s_i32_0;
                                                                                                    vm.deduct_1(host)?;
                                                                                                    'blk_42: {
                                                                                                        if l13 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            'blk_43: {
                                                                                                                if ops::i32_eqz(l128) != 0 {
                                                                                                                    s_i32_0 = 1i32;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l11, host)?;
                                                                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    'blk_44: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l129 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                                            l130 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                                                                                            l131 = l130;
                                                                                                            l132 = 6i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                                                            l133 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l133, 0u32, l129)?;
                                                                                                            ops::i32_store(vm, 0, l133, 4u32, l131)?;
                                                                                                            ops::i32_store8(vm, 0, l133, 8u32, l132)?;
                                                                                                            l134 = l133;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                                                            return Ok(l134);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, 47i32, host)?;
                                                                                                    l13 = 0i32;
                                                                                                } else {
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l39, 97i32, host)?;
                                                                                                    'blk_45: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l39, 122i32, host)?;
                                                                                                        } else {
                                                                                                            s_i32_0 = 0i32;
                                                                                                        }
                                                                                                    }
                                                                                                    'blk_46: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, ops::i32_and(ops::i32_sub(l39, 32i32), 255i32), host)?;
                                                                                                            l13 = 0i32;
                                                                                                        } else {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l39, 65i32, host)?;
                                                                                                            'blk_47: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l39, 90i32, host)?;
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_48: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, l39, host)?;
                                                                                                                    l13 = 0i32;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l39, 48i32, host)?;
                                                                                                                    'blk_49: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l39, 57i32, host)?;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = 0i32;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    'blk_50: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l39, host)?;
                                                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
                                                                                                                            l13 = 0i32;
                                                                                                                        } else {
                                                                                                                            l135 = 0i32;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                                                            l136 = s_i32_0;
                                                                                                                            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                                                                                                            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                                                                                                                            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                                                                                                                            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                                                                                                            vm.deduct_1(host)?;
                                                                                                                            l137 = l136;
                                                                                                                            l138 = 6i32;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                                                                            l139 = s_i32_0;
                                                                                                                            ops::i32_store8(vm, 0, l139, 0u32, l135)?;
                                                                                                                            ops::i32_store(vm, 0, l139, 4u32, l137)?;
                                                                                                                            ops::i32_store8(vm, 0, l139, 8u32, l138)?;
                                                                                                                            l140 = l139;
                                                                                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                                                                            return Ok(l140);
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
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l141 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l10, host)?;
    l142 = s_i32_0;
    l143 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l144 = s_i32_0;
    ops::i32_store8(vm, 0, l144, 0u32, l141)?;
    ops::i32_store(vm, 0, l144, 4u32, l142)?;
    ops::i32_store8(vm, 0, l144, 8u32, l143)?;
    l145 = l144;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l145);
    }

    #[inline(never)]
    pub fn f_d636ef45aac2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    l3 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d636ef45aac2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d636ef45aac2_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_afcc69ee79c9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    l3 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_afcc69ee79c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_afcc69ee79c9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_49db2b6be9b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
            l5 = l0;
            l6 = l4;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l7 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                    ops::i32_store8(vm, 0, l9, 1u32, l8)?;
                    s_i32_0 = l9;
                } else {
                    l10 = 0i32;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store8(vm, 0, l12, 1u32, l11)?;
                    s_i32_0 = l12;
                }
            }
            l13 = s_i32_0;
            l14 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 1u32)?;
                    l16 = s_i32_0;
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
                    ops::i32_store8(vm, 0, l18, 1u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 2u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l22, 1u32, l20)?;
                    ops::i32_store8(vm, 0, l22, 2u32, l21)?;
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 2u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l24)?;
                    ops::i32_store(vm, 0, l28, 4u32, l26)?;
                    ops::i32_store8(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 1u32)?;
            l30 = s_i32_0;
            l4 = ops::i64_add(l4, 1i64);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, 47i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l31 = l0;
                    l32 = l4;
                    s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l33 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l31, l32, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l33)?;
                            ops::i32_store8(vm, 0, l35, 1u32, l34)?;
                            s_i32_0 = l35;
                        } else {
                            l36 = 0i32;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l38, 1u32, l37)?;
                            s_i32_0 = l38;
                        }
                    }
                    l39 = s_i32_0;
                    l40 = 6i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l41 = 1i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 1u32)?;
                            l42 = s_i32_0;
                            l43 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 2u32, l43)?;
                            s_i32_0 = l44;
                        } else {
                            l45 = 0i32;
                            l46 = 0i32;
                            l47 = l40;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store8(vm, 0, l48, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l48, 1u32, l46)?;
                            ops::i32_store8(vm, 0, l48, 2u32, l47)?;
                            s_i32_0 = l48;
                        }
                    }
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                            l52 = l51;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 2u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store8(vm, 0, l54, 0u32, l50)?;
                            ops::i32_store(vm, 0, l54, 4u32, l52)?;
                            ops::i32_store8(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l55);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 1u32)?;
                    l56 = s_i32_0;
                    l4 = ops::i64_add(l4, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 34i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 34i32, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 47i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 47i32, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 65i32, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 7i32, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 66i32, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 8i32, host)?;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 84i32, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 9i32, host)?;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 78i32, host)?;
                                                            'blk_15: {
                                                                if s_i32_0 != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 10i32, host)?;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 86i32, host)?;
                                                                    'blk_16: {
                                                                        if s_i32_0 != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 11i32, host)?;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 70i32, host)?;
                                                                            'blk_17: {
                                                                                if s_i32_0 != 0 {
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 12i32, host)?;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 82i32, host)?;
                                                                                    vm.deduct_1(host)?;
                                                                                    'blk_18: {
                                                                                        if s_i32_0 != 0 {
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, 13i32, host)?;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l56, 88i32, host)?;
                                                                                            'blk_19: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    l57 = l0;
                                                                                                    l58 = l4;
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                                                                                                    'blk_20: {
                                                                                                        if ops::i64_lt_u(l58, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                            l59 = 1i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l57, l58, host)?;
                                                                                                            l60 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l61 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                                                                                                            ops::i32_store8(vm, 0, l61, 1u32, l60)?;
                                                                                                            s_i32_0 = l61;
                                                                                                        } else {
                                                                                                            l62 = 0i32;
                                                                                                            l63 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l64 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l64, 0u32, l62)?;
                                                                                                            ops::i32_store8(vm, 0, l64, 1u32, l63)?;
                                                                                                            s_i32_0 = l64;
                                                                                                        }
                                                                                                    }
                                                                                                    l65 = s_i32_0;
                                                                                                    l66 = 6i32;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
                                                                                                    'blk_21: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l67 = 1i32;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 1u32)?;
                                                                                                            l68 = s_i32_0;
                                                                                                            l69 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l70 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                                                                                                            ops::i32_store8(vm, 0, l70, 1u32, l68)?;
                                                                                                            ops::i32_store8(vm, 0, l70, 2u32, l69)?;
                                                                                                            s_i32_0 = l70;
                                                                                                        } else {
                                                                                                            l71 = 0i32;
                                                                                                            l72 = 0i32;
                                                                                                            l73 = l66;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l74 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l74, 0u32, l71)?;
                                                                                                            ops::i32_store8(vm, 0, l74, 1u32, l72)?;
                                                                                                            ops::i32_store8(vm, 0, l74, 2u32, l73)?;
                                                                                                            s_i32_0 = l74;
                                                                                                        }
                                                                                                    }
                                                                                                    l75 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                                                                                    'blk_22: {
                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                            l76 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                            l77 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                                                                                            l78 = l77;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l75, 2u32)?;
                                                                                                            l79 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                                            l80 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l80, 0u32, l76)?;
                                                                                                            ops::i32_store(vm, 0, l80, 4u32, l78)?;
                                                                                                            ops::i32_store8(vm, 0, l80, 8u32, l79)?;
                                                                                                            l81 = l80;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                            return Ok(l81);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 1u32)?;
                                                                                                    l82 = s_i32_0;
                                                                                                    l83 = l0;
                                                                                                    l84 = ops::i64_add(l4, 1i64);
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l83, 4u32)?;
                                                                                                    'blk_23: {
                                                                                                        if ops::i64_lt_u(l84, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                            l85 = 1i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l83, l84, host)?;
                                                                                                            l86 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l87 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l87, 0u32, l85)?;
                                                                                                            ops::i32_store8(vm, 0, l87, 1u32, l86)?;
                                                                                                            s_i32_0 = l87;
                                                                                                        } else {
                                                                                                            l88 = 0i32;
                                                                                                            l89 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l90 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                                                                                            ops::i32_store8(vm, 0, l90, 1u32, l89)?;
                                                                                                            s_i32_0 = l90;
                                                                                                        }
                                                                                                    }
                                                                                                    l91 = s_i32_0;
                                                                                                    l92 = 6i32;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                                                                                                    'blk_24: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l93 = 1i32;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 1u32)?;
                                                                                                            l94 = s_i32_0;
                                                                                                            l95 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l96 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l96, 0u32, l93)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 1u32, l94)?;
                                                                                                            ops::i32_store8(vm, 0, l96, 2u32, l95)?;
                                                                                                            s_i32_0 = l96;
                                                                                                        } else {
                                                                                                            l97 = 0i32;
                                                                                                            l98 = 0i32;
                                                                                                            l99 = l92;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l100 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l100, 0u32, l97)?;
                                                                                                            ops::i32_store8(vm, 0, l100, 1u32, l98)?;
                                                                                                            ops::i32_store8(vm, 0, l100, 2u32, l99)?;
                                                                                                            s_i32_0 = l100;
                                                                                                        }
                                                                                                    }
                                                                                                    l101 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
                                                                                                    'blk_25: {
                                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                                            l102 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                            l103 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                                                                                            l104 = l103;
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 2u32)?;
                                                                                                            l105 = s_i32_0;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                                            l106 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l106, 0u32, l102)?;
                                                                                                            ops::i32_store(vm, 0, l106, 4u32, l104)?;
                                                                                                            ops::i32_store8(vm, 0, l106, 8u32, l105)?;
                                                                                                            l107 = l106;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                            return Ok(l107);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l101, 1u32)?;
                                                                                                    l108 = s_i32_0;
                                                                                                    l4 = ops::i64_add(l4, 2i64);
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l82, 65i32, host)?;
                                                                                                    'blk_26: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l82, 80i32, host)?;
                                                                                                            'blk_27: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = 1i32;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l108, 65i32, host)?;
                                                                                                                    'blk_28: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = 1i32;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l108, 80i32, host)?;
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    'blk_29: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            l109 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                            l110 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                                                                                                            l111 = l110;
                                                                                                            l112 = 6i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            l113 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l113, 0u32, l109)?;
                                                                                                            ops::i32_store(vm, 0, l113, 4u32, l111)?;
                                                                                                            ops::i32_store8(vm, 0, l113, 8u32, l112)?;
                                                                                                            l114 = l113;
                                                                                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                            return Ok(l114);
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    l115 = ops::i32_and(ops::i32_sub(l82, 65i32), 255i32);
                                                                                                    l116 = 4i32;
                                                                                                    'blk_30: {
                                                                                                        if ops::i32_ge_u(l116, 8i32) != 0 {
                                                                                                            l117 = 0i32;
                                                                                                            l118 = 0i32;
                                                                                                            l119 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l120 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l120, 0u32, l117)?;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            ops::i32_store8(vm, 0, l120, 1u32, l118)?;
                                                                                                            ops::i32_store8(vm, 0, l120, 2u32, l119)?;
                                                                                                            s_i32_0 = l120;
                                                                                                        } else {
                                                                                                            l121 = 1i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l115, l116, host)?;
                                                                                                            l122 = s_i32_0;
                                                                                                            l123 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                                                            l124 = s_i32_0;
                                                                                                            vm.deduct_1(host)?;
                                                                                                            ops::i32_store8(vm, 0, l124, 0u32, l121)?;
                                                                                                            ops::i32_store8(vm, 0, l124, 1u32, l122)?;
                                                                                                            ops::i32_store8(vm, 0, l124, 2u32, l123)?;
                                                                                                            s_i32_0 = l124;
                                                                                                        }
                                                                                                    }
                                                                                                    l125 = s_i32_0;
                                                                                                    l126 = 0i32;
                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
                                                                                                    'blk_31: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 1u32)?;
                                                                                                        } else {
                                                                                                            s_i32_0 = l126;
                                                                                                        }
                                                                                                    }
                                                                                                    l127 = s_i32_0;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, ops::i32_and(ops::i32_or(l127, ops::i32_and(ops::i32_sub(l108, 65i32), 255i32)), 255i32), host)?;
                                                                                                } else {
                                                                                                    l128 = 0i32;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                    l129 = s_i32_0;
                                                                                                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                                                                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                                                                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                                                                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                                                                    l130 = l129;
                                                                                                    l131 = 6i32;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                                    l132 = s_i32_0;
                                                                                                    ops::i32_store8(vm, 0, l132, 0u32, l128)?;
                                                                                                    ops::i32_store(vm, 0, l132, 4u32, l130)?;
                                                                                                    ops::i32_store8(vm, 0, l132, 8u32, l131)?;
                                                                                                    l133 = l132;
                                                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                                                    return Ok(l133);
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
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l30, 65i32, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, 90i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_33: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, 32i32, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, 58i32, host)?;
                                    'blk_35: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l30, 46i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_36: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l30, host)?;
                        } else {
                            l134 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l135 = s_i32_0;
                            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                            l136 = l135;
                            l137 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store8(vm, 0, l138, 0u32, l134)?;
                            ops::i32_store(vm, 0, l138, 4u32, l136)?;
                            ops::i32_store8(vm, 0, l138, 8u32, l137)?;
                            l139 = l138;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l139);
                        }
                    }
                }
            }
            vm.deduct_1(host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l140 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l141 = s_i32_0;
    l142 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l143 = s_i32_0;
    ops::i32_store8(vm, 0, l143, 0u32, l140)?;
    ops::i32_store(vm, 0, l143, 4u32, l141)?;
    ops::i32_store8(vm, 0, l143, 8u32, l142)?;
    l144 = l143;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l144);
    }

    #[inline(never)]
    pub fn f_50fd6ba160a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = l0;
        }
    }
    l3 = s_i64_0;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_88dc7fad90d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                }
            }
        }
    }
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_7ac9c0227759(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                    l18 = 1114112i64;
                    l19 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_1;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l20, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                            l22 = s_i32_0;
                            s_i32_0 = l22;
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                        }
                    }
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                }
            }
        }
    }
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_e59fb5bfe9f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                }
            }
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_3eab49e320d3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, l2) != 0 {
            l4 = 1i32;
            l5 = ops::i64_add(l1, 1i64);
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i64_store(vm, 0, l7, 8u32, l5)?;
            ops::i32_store8(vm, 0, l7, 16u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            l10 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i64_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store8(vm, 0, l11, 16u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_823ac0f63fae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l3, s_i32_1) != 0 {
            l4 = 1i32;
            l5 = 1i32;
            l6 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l3, s_i32_1) != 0 {
                    l11 = 1i32;
                    l12 = 0i32;
                    l13 = ops::i64_add(l1, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l11)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i32_store8(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    l19 = 0i32;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    l23 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l18)?;
                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store8(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = l24;
                }
            }
        }
    }
    l25 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_9f1f750f634a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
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
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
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
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    l15 = 6i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l17)?;
            ops::i32_store8(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = l19;
        } else {
            l20 = 0i32;
            l21 = 0i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            l25 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l20)?;
            ops::i32_store(vm, 0, l26, 4u32, l24)?;
            ops::i32_store8(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = 0i32;
            l29 = 0i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            l33 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 8u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l28)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i32_store8(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l40 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(l40, s_i32_1) != 0 {
            l41 = l0;
            l42 = ops::i64_add(l1, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l43 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l41, l42, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l43)?;
                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                    s_i32_0 = l45;
                } else {
                    l46 = 0i32;
                    l47 = 0i64;
                    l48 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                }
            }
            l52 = s_i32_0;
            l53 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l55 = s_i32_0;
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l54)?;
                    ops::i32_store(vm, 0, l57, 4u32, l55)?;
                    ops::i32_store8(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = l57;
                } else {
                    l58 = 0i32;
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    l63 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store8(vm, 0, l64, 0u32, l58)?;
                    ops::i32_store(vm, 0, l64, 4u32, l62)?;
                    ops::i32_store8(vm, 0, l64, 8u32, l63)?;
                    s_i32_0 = l64;
                }
            }
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = 0i32;
                    l67 = 0i64;
                    l68 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    l71 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    vm.deduct_1(host)?;
                    l73 = l72;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 8u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store8(vm, 0, l75, 0u32, l66)?;
                    ops::i32_store(vm, 0, l75, 4u32, l73)?;
                    ops::i32_store8(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l76);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
            l77 = s_i32_0;
            l78 = 1i32;
            l79 = l77;
            l80 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, l79)?;
            ops::i64_store(vm, 0, l81, 8u32, l80)?;
            l82 = l81;
            l83 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l84 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l84, 0u32, l78)?;
            ops::i32_store(vm, 0, l84, 4u32, l82)?;
            ops::i32_store8(vm, 0, l84, 8u32, l83)?;
            s_i32_0 = l84;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l40, s_i32_1) != 0 {
                    l85 = ops::i64_add(l1, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l85, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            l86 = l0;
                            l87 = ops::i64_add(l1, 2i64);
                            s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                            'blk_10: {
                                if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l86, l87, host)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                    s_i32_0 = l90;
                                } else {
                                    l91 = 0i32;
                                    l92 = 0i64;
                                    l93 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                    l95 = l94;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store8(vm, 0, l96, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l96, 4u32, l95)?;
                                    s_i32_0 = l96;
                                }
                            }
                            l97 = s_i32_0;
                            l98 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l99 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                                    l100 = s_i32_0;
                                    l101 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store8(vm, 0, l102, 0u32, l99)?;
                                    ops::i32_store(vm, 0, l102, 4u32, l100)?;
                                    ops::i32_store8(vm, 0, l102, 8u32, l101)?;
                                    s_i32_0 = l102;
                                } else {
                                    l103 = 0i32;
                                    l104 = 0i64;
                                    l105 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l106 = s_i32_0;
                                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                                    l107 = l106;
                                    l108 = l98;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store8(vm, 0, l109, 0u32, l103)?;
                                    ops::i32_store(vm, 0, l109, 4u32, l107)?;
                                    ops::i32_store8(vm, 0, l109, 8u32, l108)?;
                                    s_i32_0 = l109;
                                }
                            }
                            l110 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l110, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l111 = 0i32;
                                    l112 = 0i64;
                                    l113 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l114 = s_i32_0;
                                    ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                    l115 = l114;
                                    l116 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, l115)?;
                                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                                    l118 = l117;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l110, 8u32)?;
                                    l119 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l120 = s_i32_0;
                                    ops::i32_store8(vm, 0, l120, 0u32, l111)?;
                                    ops::i32_store(vm, 0, l120, 4u32, l118)?;
                                    ops::i32_store8(vm, 0, l120, 8u32, l119)?;
                                    l121 = l120;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l121);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                            l122 = s_i32_0;
                            l123 = 1i32;
                            l124 = l122;
                            l125 = ops::i64_add(l1, 3i64);
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l126 = s_i32_0;
                            ops::i32_store(vm, 0, l126, 0u32, l124)?;
                            ops::i64_store(vm, 0, l126, 8u32, l125)?;
                            l127 = l126;
                            l128 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store8(vm, 0, l129, 0u32, l123)?;
                            ops::i32_store(vm, 0, l129, 4u32, l127)?;
                            ops::i32_store8(vm, 0, l129, 8u32, l128)?;
                            s_i32_0 = l129;
                        } else {
                            l130 = l0;
                            l131 = l85;
                            s_i32_1 = ops::i32_load(vm, 0, l130, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l131, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l132 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l130, l131, host)?;
                                    l133 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l134 = s_i32_0;
                                    ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                    ops::i32_store(vm, 0, l134, 4u32, l133)?;
                                    s_i32_0 = l134;
                                } else {
                                    l135 = 0i32;
                                    l136 = 0i64;
                                    l137 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l138 = s_i32_0;
                                    ops::i64_store(vm, 0, l138, 0u32, l136)?;
                                    ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                    l139 = l138;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l140 = s_i32_0;
                                    ops::i32_store8(vm, 0, l140, 0u32, l135)?;
                                    ops::i32_store(vm, 0, l140, 4u32, l139)?;
                                    s_i32_0 = l140;
                                }
                            }
                            l141 = s_i32_0;
                            l142 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    l143 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                                    l144 = s_i32_0;
                                    l145 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l146 = s_i32_0;
                                    ops::i32_store8(vm, 0, l146, 0u32, l143)?;
                                    ops::i32_store(vm, 0, l146, 4u32, l144)?;
                                    ops::i32_store8(vm, 0, l146, 8u32, l145)?;
                                    s_i32_0 = l146;
                                } else {
                                    l147 = 0i32;
                                    l148 = 0i64;
                                    l149 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l150 = s_i32_0;
                                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                                    l151 = l150;
                                    l152 = l142;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store8(vm, 0, l153, 0u32, l147)?;
                                    ops::i32_store(vm, 0, l153, 4u32, l151)?;
                                    ops::i32_store8(vm, 0, l153, 8u32, l152)?;
                                    s_i32_0 = l153;
                                }
                            }
                            l154 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l154, 0u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l155 = 0i32;
                                    l156 = 0i64;
                                    l157 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l158 = s_i32_0;
                                    ops::i64_store(vm, 0, l158, 0u32, l156)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l158, 8u32, l157)?;
                                    l159 = l158;
                                    l160 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l161 = s_i32_0;
                                    ops::i32_store(vm, 0, l161, 0u32, l159)?;
                                    ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                    l162 = l161;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l154, 8u32)?;
                                    l163 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l164 = s_i32_0;
                                    ops::i32_store8(vm, 0, l164, 0u32, l155)?;
                                    ops::i32_store(vm, 0, l164, 4u32, l162)?;
                                    ops::i32_store8(vm, 0, l164, 8u32, l163)?;
                                    l165 = l164;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l165);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l154, 4u32)?;
                            l166 = s_i32_0;
                            l167 = 1i32;
                            l168 = l166;
                            l169 = ops::i64_add(l1, 2i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l170 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l170, 0u32, l168)?;
                            ops::i64_store(vm, 0, l170, 8u32, l169)?;
                            l171 = l170;
                            l172 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store8(vm, 0, l173, 0u32, l167)?;
                            ops::i32_store(vm, 0, l173, 4u32, l171)?;
                            ops::i32_store8(vm, 0, l173, 8u32, l172)?;
                            s_i32_0 = l173;
                        }
                    }
                } else {
                    l174 = 1i32;
                    l175 = l39;
                    l176 = ops::i64_add(l1, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l177 = s_i32_0;
                    ops::i32_store(vm, 0, l177, 0u32, l175)?;
                    ops::i64_store(vm, 0, l177, 8u32, l176)?;
                    l178 = l177;
                    l179 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store8(vm, 0, l180, 0u32, l174)?;
                    ops::i32_store(vm, 0, l180, 4u32, l178)?;
                    ops::i32_store8(vm, 0, l180, 8u32, l179)?;
                    s_i32_0 = l180;
                }
            }
        }
    }
    l181 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l181);
    }

    #[inline(never)]
    pub fn f_166bd8fdb418(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l3 = 1i32;
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            l11 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l3)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l17 = 0i32;
                    l18 = 0i32;
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l18)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    l24 = l23;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l17)?;
                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                    ops::i32_store8(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l30);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l31 = s_i32_0;
            l32 = 1i32;
            l33 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l33)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
            l37 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            l40 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l32)?;
            ops::i32_store(vm, 0, l41, 4u32, l39)?;
            ops::i32_store8(vm, 0, l41, 8u32, l40)?;
            s_i32_0 = l41;
        }
    }
    l42 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_47645488cf6d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 1114111i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 55296i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l8, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l9 = 57343i64;
                    l10 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_1;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l11, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_9d2071a34b13(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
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
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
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
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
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
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l15 = ops::i64_extend_i32_u(s_i32_0);
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i64_lt_u(l3, l15) != 0 {
                    s_i32_0 = ops::i32_eqz(l16);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l17 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l17, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l16 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l17, s_i32_1) != 0 {
                            l18 = l0;
                            l19 = ops::i64_add(l3, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                            'blk_7: {
                                if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l20 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l19, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l22 = s_i32_0;
                                    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                    s_i32_0 = l22;
                                } else {
                                    l23 = 0i32;
                                    l24 = 0i64;
                                    l25 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i32_store8(vm, 0, l28, 0u32, l23)?;
                                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                    s_i32_0 = l28;
                                }
                            }
                            l29 = s_i32_0;
                            l30 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l31 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    l32 = s_i32_0;
                                    l33 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l34 = s_i32_0;
                                    ops::i32_store8(vm, 0, l34, 0u32, l31)?;
                                    ops::i32_store(vm, 0, l34, 4u32, l32)?;
                                    ops::i32_store8(vm, 0, l34, 8u32, l33)?;
                                    s_i32_0 = l34;
                                } else {
                                    l35 = 0i32;
                                    l36 = 0i64;
                                    l37 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    l40 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store8(vm, 0, l41, 0u32, l35)?;
                                    ops::i32_store(vm, 0, l41, 4u32, l39)?;
                                    ops::i32_store8(vm, 0, l41, 8u32, l40)?;
                                    s_i32_0 = l41;
                                }
                            }
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l43 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                    l45 = l44;
                                    l46 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                    l48 = l47;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 8u32)?;
                                    l49 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l50 = s_i32_0;
                                    ops::i32_store8(vm, 0, l50, 0u32, l43)?;
                                    ops::i32_store(vm, 0, l50, 4u32, l48)?;
                                    ops::i32_store8(vm, 0, l50, 8u32, l49)?;
                                    l51 = l50;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l51);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                            l52 = s_i32_0;
                            l3 = ops::i64_add(l3, 2i64);
                            s_i32_0 = l52;
                        } else {
                            l53 = l0;
                            l54 = l3;
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            'blk_10: {
                                if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l55 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                    s_i32_0 = l57;
                                } else {
                                    l58 = 0i32;
                                    l59 = 0i64;
                                    l60 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                    l62 = l61;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store8(vm, 0, l63, 0u32, l58)?;
                                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                    s_i32_0 = l63;
                                }
                            }
                            l64 = s_i32_0;
                            l65 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l66 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                                    l67 = s_i32_0;
                                    l68 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store8(vm, 0, l69, 0u32, l66)?;
                                    ops::i32_store(vm, 0, l69, 4u32, l67)?;
                                    ops::i32_store8(vm, 0, l69, 8u32, l68)?;
                                    s_i32_0 = l69;
                                } else {
                                    l70 = 0i32;
                                    l71 = 0i64;
                                    l72 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                    l74 = l73;
                                    l75 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store8(vm, 0, l76, 0u32, l70)?;
                                    ops::i32_store(vm, 0, l76, 4u32, l74)?;
                                    ops::i32_store8(vm, 0, l76, 8u32, l75)?;
                                    s_i32_0 = l76;
                                }
                            }
                            l77 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l78 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    l80 = l79;
                                    l81 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l80)?;
                                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                    l83 = l82;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l77, 8u32)?;
                                    l84 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store8(vm, 0, l85, 0u32, l78)?;
                                    ops::i32_store(vm, 0, l85, 4u32, l83)?;
                                    ops::i32_store8(vm, 0, l85, 8u32, l84)?;
                                    l86 = l85;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l86);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                            l87 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            s_i32_0 = l87;
                        }
                    }
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l88, host)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l89 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                            l91 = l90;
                            l92 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i32_store(vm, 0, l93, 0u32, l91)?;
                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                            l94 = l93;
                            l95 = 4i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store8(vm, 0, l96, 0u32, l89)?;
                            ops::i32_store(vm, 0, l96, 4u32, l94)?;
                            ops::i32_store8(vm, 0, l96, 8u32, l95)?;
                            l97 = l96;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l97);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l14, l88, host)?;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_14: {
        if ops::i32_eqz(l16) != 0 {
            l98 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            l101 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            l104 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l105 = s_i32_0;
            ops::i32_store8(vm, 0, l105, 0u32, l98)?;
            ops::i32_store(vm, 0, l105, 4u32, l103)?;
            ops::i32_store8(vm, 0, l105, 8u32, l104)?;
            l106 = l105;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l106);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l14, host)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l108 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            l111 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l112 = s_i32_0;
            ops::i32_store(vm, 0, l112, 0u32, l110)?;
            ops::i64_store(vm, 0, l112, 8u32, l111)?;
            l113 = l112;
            l114 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l115 = s_i32_0;
            ops::i32_store8(vm, 0, l115, 0u32, l108)?;
            ops::i32_store(vm, 0, l115, 4u32, l113)?;
            ops::i32_store8(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l116);
        } else {
        }
    }
    l117 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l107, host)?;
    l118 = s_i32_0;
    l119 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, l118)?;
    ops::i64_store(vm, 0, l120, 8u32, l119)?;
    l121 = l120;
    l122 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l123 = s_i32_0;
    ops::i32_store8(vm, 0, l123, 0u32, l117)?;
    ops::i32_store(vm, 0, l123, 4u32, l121)?;
    ops::i32_store8(vm, 0, l123, 8u32, l122)?;
    l124 = l123;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l124);
    }

    #[inline(never)]
    pub fn f_05afa71f9ecc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l4 = 0i32;
                    l5 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    l8 = 0i64;
                    l9 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l5)?;
                    ops::i32_store(vm, 0, l12, 4u32, l7)?;
                    ops::i32_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l4)?;
                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l20 = s_i32_0;
            l21 = 1i32;
            l22 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l23 = s_i32_0;
            l24 = 0i64;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l22)?;
            ops::i32_store(vm, 0, l28, 4u32, l23)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
            l30 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l21)?;
            ops::i32_store(vm, 0, l34, 4u32, l32)?;
            ops::i32_store8(vm, 0, l34, 8u32, l33)?;
            s_i32_0 = l34;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 0i32;
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    l40 = 0i64;
                    l41 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l37)?;
                    ops::i32_store(vm, 0, l44, 4u32, l39)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 8u32)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l36)?;
                    ops::i32_store(vm, 0, l50, 4u32, l48)?;
                    ops::i32_store8(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l51);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l52 = s_i32_0;
            l53 = 1i32;
            l54 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l54)?;
            ops::i32_store(vm, 0, l58, 4u32, l56)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            s_i64_0 = ops::i64_load(vm, 0, l52, 8u32)?;
            l60 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l53)?;
            ops::i32_store(vm, 0, l64, 4u32, l62)?;
            ops::i32_store8(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = l64;
        }
    }
    l65 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_bdb9e144d4ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l33: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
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
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l4 = 0i32;
                    l5 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    l8 = 0i64;
                    l9 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l5)?;
                    ops::i32_store(vm, 0, l21, 4u32, l7)?;
                    ops::i32_store(vm, 0, l21, 8u32, l11)?;
                    ops::i32_store(vm, 0, l21, 12u32, l20)?;
                    l22 = l21;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l4)?;
                    ops::i32_store(vm, 0, l27, 4u32, l25)?;
                    ops::i32_store8(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l29 = s_i32_0;
            l30 = 1i32;
            l31 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            l32 = s_i32_0;
            l33 = 0i64;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, l41)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            l45 = l44;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l31)?;
            ops::i32_store(vm, 0, l46, 4u32, l32)?;
            ops::i32_store(vm, 0, l46, 8u32, l36)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
            l48 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l30)?;
            ops::i32_store(vm, 0, l52, 4u32, l50)?;
            ops::i32_store8(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = l52;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l54 = 0i32;
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    l58 = 0i64;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    l62 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l62)?;
                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l66)?;
                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l55)?;
                    ops::i32_store(vm, 0, l71, 4u32, l57)?;
                    ops::i32_store(vm, 0, l71, 8u32, l61)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    l73 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    l75 = l74;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 8u32)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store8(vm, 0, l77, 0u32, l54)?;
                    ops::i32_store(vm, 0, l77, 4u32, l75)?;
                    ops::i32_store8(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l78);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l79 = s_i32_0;
            l80 = 1i32;
            l81 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l84 = s_i32_0;
            l85 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l88 = s_i32_0;
            ops::i32_store8(vm, 0, l88, 0u32, l85)?;
            ops::i32_store(vm, 0, l88, 4u32, l87)?;
            l89 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, l89)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l92, 4u32, l91)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l81)?;
            ops::i32_store(vm, 0, l94, 4u32, l83)?;
            ops::i32_store(vm, 0, l94, 8u32, l84)?;
            ops::i32_store(vm, 0, l94, 12u32, l93)?;
            l95 = l94;
            s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
            l96 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, l95)?;
            ops::i64_store(vm, 0, l97, 8u32, l96)?;
            l98 = l97;
            l99 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l100 = s_i32_0;
            ops::i32_store8(vm, 0, l100, 0u32, l80)?;
            ops::i32_store(vm, 0, l100, 4u32, l98)?;
            ops::i32_store8(vm, 0, l100, 8u32, l99)?;
            s_i32_0 = l100;
        }
    }
    l101 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l101);
    }

    #[inline(never)]
    pub fn f_4474cd0f6025(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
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
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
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
    let mut l59: i32 = 0i32;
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
    let mut l81: i64 = 0i64;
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
    let mut l94: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = l1;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l5, l4) != 0 {
                    s_i32_0 = ops::i32_eqz(l6);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    l6 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l7, s_i32_1) != 0 {
                            l8 = l0;
                            l9 = ops::i64_add(l5, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                            'blk_6: {
                                if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l10 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
                                    l11 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l12 = s_i32_0;
                                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                                    s_i32_0 = l12;
                                } else {
                                    l13 = 0i32;
                                    l14 = 0i64;
                                    l15 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                    l17 = l16;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                                    s_i32_0 = l18;
                                }
                            }
                            l19 = s_i32_0;
                            l20 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l21 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                                    l22 = s_i32_0;
                                    l23 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l24 = s_i32_0;
                                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                                    ops::i32_store(vm, 0, l24, 4u32, l22)?;
                                    ops::i32_store8(vm, 0, l24, 8u32, l23)?;
                                    s_i32_0 = l24;
                                } else {
                                    l25 = 0i32;
                                    l26 = 0i64;
                                    l27 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                                    l29 = l28;
                                    l30 = l20;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l31 = s_i32_0;
                                    ops::i32_store8(vm, 0, l31, 0u32, l25)?;
                                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                                    ops::i32_store8(vm, 0, l31, 8u32, l30)?;
                                    s_i32_0 = l31;
                                }
                            }
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l33 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l34 = s_i32_0;
                                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                                    l35 = l34;
                                    l36 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, l35)?;
                                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                    l38 = l37;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 8u32)?;
                                    l39 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store8(vm, 0, l40, 0u32, l33)?;
                                    ops::i32_store(vm, 0, l40, 4u32, l38)?;
                                    ops::i32_store8(vm, 0, l40, 8u32, l39)?;
                                    l41 = l40;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l41);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                            l42 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l42, host)?;
                            l5 = ops::i64_add(l5, 2i64);
                        } else {
                            l43 = l0;
                            l44 = l5;
                            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                            'blk_9: {
                                if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l45 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l43, l44, host)?;
                                    l46 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                                    s_i32_0 = l47;
                                } else {
                                    l48 = 0i32;
                                    l49 = 0i64;
                                    l50 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                    l52 = l51;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store8(vm, 0, l53, 0u32, l48)?;
                                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                                    s_i32_0 = l53;
                                }
                            }
                            l54 = s_i32_0;
                            l55 = 6i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l56 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                                    l57 = s_i32_0;
                                    l58 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                                    ops::i32_store(vm, 0, l59, 4u32, l57)?;
                                    ops::i32_store8(vm, 0, l59, 8u32, l58)?;
                                    s_i32_0 = l59;
                                } else {
                                    l60 = 0i32;
                                    l61 = 0i64;
                                    l62 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                    l64 = l63;
                                    l65 = l55;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store8(vm, 0, l66, 0u32, l60)?;
                                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                                    ops::i32_store8(vm, 0, l66, 8u32, l65)?;
                                    s_i32_0 = l66;
                                }
                            }
                            l67 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l68 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                                    l70 = l69;
                                    l71 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store(vm, 0, l72, 0u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    l73 = l72;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 8u32)?;
                                    l74 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i32_store8(vm, 0, l75, 0u32, l68)?;
                                    ops::i32_store(vm, 0, l75, 4u32, l73)?;
                                    ops::i32_store8(vm, 0, l75, 8u32, l74)?;
                                    l76 = l75;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l76);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                            l77 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l77, host)?;
                            l5 = ops::i64_add(l5, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_12: {
        if ops::i32_eqz(l6) != 0 {
            l78 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            l81 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l80)?;
            ops::i64_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            l84 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l78)?;
            ops::i32_store(vm, 0, l85, 4u32, l83)?;
            ops::i32_store8(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l86);
        } else {
        }
    }
    l87 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l88 = s_i32_0;
    l89 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, l88)?;
    ops::i64_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    l92 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l93 = s_i32_0;
    ops::i32_store8(vm, 0, l93, 0u32, l87)?;
    ops::i32_store(vm, 0, l93, 4u32, l91)?;
    ops::i32_store8(vm, 0, l93, 8u32, l92)?;
    l94 = l93;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_ce31c15cbeaa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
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
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l7, s_i32_1);
                }
            }
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l7, s_i32_1);
                }
            }
            l9 = s_i32_0;
            'blk_5: {
                if l8 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l9;
                }
            }
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            'blk_7: {
                if l8 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                }
            }
            l10 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l7, s_i32_1);
                }
            }
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l2, l6, host)?;
            l12 = s_i32_0;
            l6 = ops::i64_add(l6, 1i64);
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    'blk_11: {
                        if ops::i64_lt_u(l6, l5) != 0 {
                            s_i32_0 = ops::i32_eqz(l14);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
                    l15 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eq(l15, l10) != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                            l14 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_13: {
                                if ops::i32_eq(l15, s_i32_1) != 0 {
                                    l16 = l0;
                                    l17 = ops::i64_add(l6, 1i64);
                                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                                    'blk_14: {
                                        if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l18 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
                                            l19 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                            l20 = s_i32_0;
                                            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                                            ops::i32_store(vm, 0, l20, 4u32, l19)?;
                                            s_i32_0 = l20;
                                        } else {
                                            l21 = 0i32;
                                            l22 = 0i64;
                                            l23 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l24 = s_i32_0;
                                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                            l25 = l24;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                            l26 = s_i32_0;
                                            ops::i32_store8(vm, 0, l26, 0u32, l21)?;
                                            ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                            s_i32_0 = l26;
                                        }
                                    }
                                    l27 = s_i32_0;
                                    l28 = 6i32;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            l29 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                            l30 = s_i32_0;
                                            l31 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l32 = s_i32_0;
                                            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                                            ops::i32_store(vm, 0, l32, 4u32, l30)?;
                                            ops::i32_store8(vm, 0, l32, 8u32, l31)?;
                                            s_i32_0 = l32;
                                        } else {
                                            l33 = 0i32;
                                            l34 = 0i64;
                                            l35 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l36 = s_i32_0;
                                            ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                            l37 = l36;
                                            l38 = l28;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l37)?;
                                            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
                                            s_i32_0 = l39;
                                        }
                                    }
                                    l40 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l41 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l42 = s_i32_0;
                                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                            l43 = l42;
                                            l44 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l45 = s_i32_0;
                                            ops::i32_store(vm, 0, l45, 0u32, l43)?;
                                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                                            l46 = l45;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 8u32)?;
                                            l47 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l48 = s_i32_0;
                                            ops::i32_store8(vm, 0, l48, 0u32, l41)?;
                                            ops::i32_store(vm, 0, l48, 4u32, l46)?;
                                            ops::i32_store8(vm, 0, l48, 8u32, l47)?;
                                            l49 = l48;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l49);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                    l50 = s_i32_0;
                                    l6 = ops::i64_add(l6, 2i64);
                                    s_i32_0 = l50;
                                } else {
                                    l51 = l0;
                                    l52 = l6;
                                    s_i32_1 = ops::i32_load(vm, 0, l51, 4u32)?;
                                    'blk_17: {
                                        if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l53 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l51, l52, host)?;
                                            l54 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                            l55 = s_i32_0;
                                            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
                                            ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                            s_i32_0 = l55;
                                        } else {
                                            l56 = 0i32;
                                            l57 = 0i64;
                                            l58 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l59 = s_i32_0;
                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                            l60 = l59;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                            l61 = s_i32_0;
                                            ops::i32_store8(vm, 0, l61, 0u32, l56)?;
                                            ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                            s_i32_0 = l61;
                                        }
                                    }
                                    l62 = s_i32_0;
                                    l63 = 6i32;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            l64 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                            l65 = s_i32_0;
                                            l66 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l67 = s_i32_0;
                                            ops::i32_store8(vm, 0, l67, 0u32, l64)?;
                                            ops::i32_store(vm, 0, l67, 4u32, l65)?;
                                            ops::i32_store8(vm, 0, l67, 8u32, l66)?;
                                            s_i32_0 = l67;
                                        } else {
                                            l68 = 0i32;
                                            l69 = 0i64;
                                            l70 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l71 = s_i32_0;
                                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                                            l72 = l71;
                                            l73 = l63;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l74 = s_i32_0;
                                            ops::i32_store8(vm, 0, l74, 0u32, l68)?;
                                            ops::i32_store(vm, 0, l74, 4u32, l72)?;
                                            ops::i32_store8(vm, 0, l74, 8u32, l73)?;
                                            s_i32_0 = l74;
                                        }
                                    }
                                    l75 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                    'blk_19: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l76 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l77 = s_i32_0;
                                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                            l78 = l77;
                                            l79 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                            l80 = s_i32_0;
                                            ops::i32_store(vm, 0, l80, 0u32, l78)?;
                                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                                            l81 = l80;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l75, 8u32)?;
                                            l82 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                            l83 = s_i32_0;
                                            ops::i32_store8(vm, 0, l83, 0u32, l76)?;
                                            ops::i32_store(vm, 0, l83, 4u32, l81)?;
                                            ops::i32_store8(vm, 0, l83, 8u32, l82)?;
                                            l84 = l83;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l84);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                    l85 = s_i32_0;
                                    l6 = ops::i64_add(l6, 1i64);
                                    s_i32_0 = l85;
                                }
                            }
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l86, host)?;
                            'blk_20: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l87 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                                    l89 = l88;
                                    l90 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, l89)?;
                                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                    l92 = l91;
                                    l93 = 4i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store8(vm, 0, l94, 0u32, l87)?;
                                    ops::i32_store(vm, 0, l94, 4u32, l92)?;
                                    ops::i32_store8(vm, 0, l94, 8u32, l93)?;
                                    l95 = l94;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l95);
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l86, host)?;
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            'blk_21: {
                if ops::i32_eqz(l14) != 0 {
                    l96 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    l98 = l97;
                    l99 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, l98)?;
                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                    l101 = l100;
                    l102 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store8(vm, 0, l103, 0u32, l96)?;
                    ops::i32_store(vm, 0, l103, 4u32, l101)?;
                    ops::i32_store8(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l13, host)?;
            l105 = s_i32_0;
            l106 = 32i64;
            l107 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l108 = s_i32_1;
            ops::i64_store(vm, 0, l108, 0u32, l106)?;
            ops::i64_store(vm, 0, l108, 8u32, l107)?;
            l109 = l108;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 20i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 16u32, l109)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l105, l110, host)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    s_i32_0 = l111;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l105, host)?;
                }
            }
            l112 = s_i32_0;
            l113 = l11;
            l114 = l112;
            l115 = l12;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
            l116 = s_i32_1;
            ops::i32_store8(vm, 0, l116, 0u32, l113)?;
            ops::i32_store(vm, 0, l116, 4u32, l114)?;
            ops::i32_store(vm, 0, l116, 8u32, l115)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l116, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l117 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l118 = s_i32_0;
    l119 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, l118)?;
    ops::i64_store(vm, 0, l120, 8u32, l119)?;
    l121 = l120;
    l122 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 12i32, host)?;
    l123 = s_i32_0;
    ops::i32_store8(vm, 0, l123, 0u32, l117)?;
    ops::i32_store(vm, 0, l123, 4u32, l121)?;
    ops::i32_store8(vm, 0, l123, 8u32, l122)?;
    l124 = l123;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l124);
    }

    #[inline(never)]
    pub fn f_a0facf4ab279(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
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
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l14)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i32_store8(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l3, 1i64), s_i32_2, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 16u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l24)?;
            ops::i32_store(vm, 0, l31, 4u32, l29)?;
            ops::i32_store8(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
    l3 = s_i64_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 16u32)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l34)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 4u32, l39)?;
            ops::i32_store8(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l42);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
    l3 = s_i64_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            l47 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l46)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 16u32)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l44)?;
            ops::i32_store(vm, 0, l51, 4u32, l49)?;
            ops::i32_store8(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l52);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
    l3 = s_i64_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            l57 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 16u32)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l61 = s_i32_0;
            ops::i32_store8(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l59)?;
            ops::i32_store8(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l62);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l53, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            l67 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 8u32)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l64)?;
            ops::i32_store(vm, 0, l71, 4u32, l69)?;
            ops::i32_store8(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l72);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
    l74 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
    l76 = s_i32_0;
    l77 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l77, l76) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l75, ops::i32_mul(l77, 4i32)), 0u32)?;
            l78 = s_i32_0;
            'blk_10: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l78, host)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l79 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                        ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                        l81 = l80;
                        l82 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l83 = s_i32_0;
                        ops::i32_store(vm, 0, l83, 0u32, l81)?;
                        ops::i64_store(vm, 0, l83, 8u32, l82)?;
                        l84 = l83;
                        l85 = 4i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                        l86 = s_i32_0;
                        ops::i32_store8(vm, 0, l86, 0u32, l79)?;
                        ops::i32_store(vm, 0, l86, 4u32, l84)?;
                        ops::i32_store8(vm, 0, l86, 8u32, l85)?;
                        l87 = l86;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l87);
                    } else {
                    }
                }
            }
            l77 = ops::i32_add(l77, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l73, 8u32)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, s_i64_1, s_i32_2, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l89 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            l92 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            l94 = l93;
            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 16u32)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l89)?;
            ops::i32_store(vm, 0, l96, 4u32, l94)?;
            ops::i32_store8(vm, 0, l96, 8u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l97);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l88, 8u32)?;
    l3 = s_i64_0;
    l98 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
    l99 = s_i32_0;
    l100 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, l99)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    l102 = l101;
    l103 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l104 = s_i32_0;
    ops::i32_store8(vm, 0, l104, 0u32, l98)?;
    ops::i32_store(vm, 0, l104, 4u32, l102)?;
    ops::i32_store8(vm, 0, l104, 8u32, l103)?;
    l105 = l104;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l105);
    }

    #[inline(never)]
    pub fn f_5f3f824af017(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l14)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i32_store8(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l3, 1i64), s_i32_2, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 16u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l24)?;
            ops::i32_store(vm, 0, l31, 4u32, l29)?;
            ops::i32_store8(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l3, 1i64), host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l3 = ops::i64_add(l3, 2i64);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    l35 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            'blk_9: {
                if ops::i64_lt_u(l3, l34) != 0 {
                    s_i32_0 = ops::i32_eqz(l35);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
            l36 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l36, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l35 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l36, s_i32_1) != 0 {
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                            l37 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l38 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                    l40 = l39;
                                    l41 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store(vm, 0, l42, 0u32, l40)?;
                                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                    l43 = l42;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 8u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store8(vm, 0, l45, 0u32, l38)?;
                                    ops::i32_store(vm, 0, l45, 4u32, l43)?;
                                    ops::i32_store8(vm, 0, l45, 8u32, l44)?;
                                    l46 = l45;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l46);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                            l47 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l33, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_13: {
        if ops::i32_eqz(l35) != 0 {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            l54 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l48)?;
            ops::i32_store(vm, 0, l55, 4u32, l53)?;
            ops::i32_store8(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l56);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
    'blk_14: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.deduct_1(host)?;
            l58 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 16u32)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l58)?;
            ops::i32_store(vm, 0, l65, 4u32, l63)?;
            ops::i32_store8(vm, 0, l65, 8u32, l64)?;
            l66 = l65;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l66);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i64_0 = ops::i64_load(vm, 0, l57, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l33, host)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            l71 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            l74 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l68)?;
            ops::i32_store(vm, 0, l75, 4u32, l73)?;
            ops::i32_store8(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l76);
        } else {
        }
    }
    l77 = 1i32;
    l78 = l67;
    l79 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    l82 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l83 = s_i32_0;
    ops::i32_store8(vm, 0, l83, 0u32, l77)?;
    ops::i32_store(vm, 0, l83, 4u32, l81)?;
    ops::i32_store8(vm, 0, l83, 8u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_0608106e4e61(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 6i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l5 = s_i32_0;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i32;
            l10 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store8(vm, 0, l16, 1u32, l14)?;
            ops::i32_store8(vm, 0, l16, 2u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l18 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ge_u(l18, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l18, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = 1i32;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            l20 = ops::i32_sub(l18, s_i32_1);
            'blk_5: {
                if ops::i32_le_u(l20, 255i32) != 0 {
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
                    l22 = s_i32_0;
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l24, 1u32, l22)?;
                    ops::i32_store8(vm, 0, l24, 2u32, l23)?;
                    s_i32_0 = l24;
                } else {
                    l25 = 0i32;
                    l26 = 0i32;
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store8(vm, 0, l28, 1u32, l26)?;
                    ops::i32_store8(vm, 0, l28, 2u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l30 = 0i32;
                    l31 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 2u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store8(vm, 0, l33, 1u32, l31)?;
                    ops::i32_store8(vm, 0, l33, 2u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 1u32)?;
            l35 = s_i32_0;
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l19)?;
            ops::i32_store8(vm, 0, l37, 1u32, l35)?;
            ops::i32_store8(vm, 0, l37, 2u32, l36)?;
            s_i32_0 = l37;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l18, s_i32_1) != 0 {
                    l38 = 1i32;
                    l39 = 64i32;
                    l40 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l41, 1u32, l39)?;
                    ops::i32_store8(vm, 0, l41, 2u32, l40)?;
                    s_i32_0 = l41;
                } else {
                    l42 = 0i32;
                    l43 = 0i32;
                    l44 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store8(vm, 0, l45, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l45, 1u32, l43)?;
                    ops::i32_store8(vm, 0, l45, 2u32, l44)?;
                    s_i32_0 = l45;
                }
            }
        }
    }
    l46 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_69ac1fa81fc2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            l6 = 0i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l5)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l3 = ops::i64_add(l3, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l13 = 0i32;
            l14 = 0i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            l18 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l13)?;
            ops::i32_store(vm, 0, l19, 4u32, l17)?;
            ops::i32_store8(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l21 = ops::i64_extend_i32_u(s_i32_0);
    l22 = 0i64;
    l23 = 0i64;
    l24 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l3, l21) != 0 {
                    s_i32_0 = ops::i32_eqz(l24);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l24 = 1i32;
                } else {
                    l25 = l0;
                    l26 = l3;
                    s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l27 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                            ops::i32_store(vm, 0, l29, 4u32, l28)?;
                            s_i32_0 = l29;
                        } else {
                            l30 = 0i32;
                            l31 = 0i64;
                            l32 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            l34 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l30)?;
                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                            s_i32_0 = l35;
                        }
                    }
                    l36 = s_i32_0;
                    l37 = 6i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l38 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                            l39 = s_i32_0;
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                            ops::i32_store(vm, 0, l41, 4u32, l39)?;
                            ops::i32_store8(vm, 0, l41, 8u32, l40)?;
                            s_i32_0 = l41;
                        } else {
                            l42 = 0i32;
                            l43 = 0i64;
                            l44 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i64_store(vm, 0, l45, 0u32, l43)?;
                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                            l46 = l45;
                            l47 = l37;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store8(vm, 0, l48, 0u32, l42)?;
                            ops::i32_store(vm, 0, l48, 4u32, l46)?;
                            ops::i32_store8(vm, 0, l48, 8u32, l47)?;
                            s_i32_0 = l48;
                        }
                    }
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = 0i32;
                            l51 = 0i64;
                            l52 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i64_store(vm, 0, l53, 0u32, l51)?;
                            ops::i64_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 8u32)?;
                            l55 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store8(vm, 0, l56, 0u32, l50)?;
                            ops::i32_store(vm, 0, l56, 4u32, l54)?;
                            ops::i32_store8(vm, 0, l56, 8u32, l55)?;
                            l57 = l56;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l57);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l58 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l58, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l60 = 0i32;
                            l61 = 0i64;
                            l62 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i64_store(vm, 0, l63, 0u32, l61)?;
                            ops::i64_store(vm, 0, l63, 8u32, l62)?;
                            l64 = l63;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 2u32)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store8(vm, 0, l66, 0u32, l60)?;
                            ops::i32_store(vm, 0, l66, 4u32, l64)?;
                            ops::i32_store8(vm, 0, l66, 8u32, l65)?;
                            l67 = l66;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l67);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 1u32)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l68, 64i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l69 = 0i32;
                            l70 = 0i64;
                            l71 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                            l73 = l72;
                            l74 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l69)?;
                            ops::i32_store(vm, 0, l75, 4u32, l73)?;
                            ops::i32_store8(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l76);
                        } else {
                        }
                    }
                    l77 = l22;
                    l78 = 64i64;
                    'blk_13: {
                        if ops::i64_eq(l77, 0i64) != 0 {
                            l79 = 1i32;
                            l80 = 0i64;
                            l81 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l82 = s_i32_0;
                            ops::i32_store8(vm, 0, l82, 0u32, l79)?;
                            ops::i64_store(vm, 0, l82, 8u32, l80)?;
                            ops::i32_store8(vm, 0, l82, 16u32, l81)?;
                            s_i32_0 = l82;
                        } else {
                            s_i64_1 = ops::i64_div_u(-1i64, l77)?;
                            'blk_14: {
                                if ops::i64_le_u(l78, s_i64_1) != 0 {
                                    l83 = 1i32;
                                    l84 = ops::i64_mul(l77, l78);
                                    l85 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store8(vm, 0, l86, 0u32, l83)?;
                                    ops::i64_store(vm, 0, l86, 8u32, l84)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l86, 16u32, l85)?;
                                    s_i32_0 = l86;
                                } else {
                                    l87 = 0i32;
                                    l88 = 0i64;
                                    l89 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l87)?;
                                    ops::i64_store(vm, 0, l90, 8u32, l88)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l90, 16u32, l89)?;
                                    s_i32_0 = l90;
                                }
                            }
                        }
                    }
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                    vm.deduct_1(host)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l92 = 0i32;
                            l93 = 0i64;
                            l94 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i64_store(vm, 0, l95, 0u32, l93)?;
                            ops::i64_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 16u32)?;
                            l97 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store8(vm, 0, l98, 0u32, l92)?;
                            ops::i32_store(vm, 0, l98, 4u32, l96)?;
                            ops::i32_store8(vm, 0, l98, 8u32, l97)?;
                            l99 = l98;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l99);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l91, 8u32)?;
                    l100 = s_i64_0;
                    l101 = l100;
                    l102 = ops::i64_extend_i32_u(ops::i32_and(l68, 255i32));
                    l103 = ops::i64_add(l101, l102);
                    'blk_16: {
                        if ops::i64_ge_u(l103, l101) != 0 {
                            l104 = 1i32;
                            l105 = l103;
                            l106 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store8(vm, 0, l107, 0u32, l104)?;
                            ops::i64_store(vm, 0, l107, 8u32, l105)?;
                            ops::i32_store8(vm, 0, l107, 16u32, l106)?;
                            s_i32_0 = l107;
                        } else {
                            l108 = 0i32;
                            l109 = 0i64;
                            l110 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store8(vm, 0, l111, 0u32, l108)?;
                            ops::i64_store(vm, 0, l111, 8u32, l109)?;
                            ops::i32_store8(vm, 0, l111, 16u32, l110)?;
                            s_i32_0 = l111;
                        }
                    }
                    l112 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l113 = 0i32;
                            l114 = 0i64;
                            l115 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l116 = s_i32_0;
                            ops::i64_store(vm, 0, l116, 0u32, l114)?;
                            ops::i64_store(vm, 0, l116, 8u32, l115)?;
                            l117 = l116;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 16u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store8(vm, 0, l119, 0u32, l113)?;
                            ops::i32_store(vm, 0, l119, 4u32, l117)?;
                            ops::i32_store8(vm, 0, l119, 8u32, l118)?;
                            l120 = l119;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l120);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l112, 8u32)?;
                    l22 = s_i64_0;
                    l23 = ops::i64_add(l23, 1i64);
                    l3 = ops::i64_add(l3, 1i64);
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_18: {
        if ops::i32_eqz(l24) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i64_eq(l23, 0i64);
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l121 = 0i32;
            l122 = 0i64;
            l123 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            l126 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l127 = s_i32_0;
            ops::i32_store8(vm, 0, l127, 0u32, l121)?;
            ops::i32_store(vm, 0, l127, 4u32, l125)?;
            ops::i32_store8(vm, 0, l127, 8u32, l126)?;
            l128 = l127;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l128);
        } else {
        }
    }
    l129 = 1i32;
    l130 = l22;
    l131 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l132 = s_i32_0;
    ops::i64_store(vm, 0, l132, 0u32, l130)?;
    ops::i64_store(vm, 0, l132, 8u32, l131)?;
    l133 = l132;
    l134 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l135 = s_i32_0;
    ops::i32_store8(vm, 0, l135, 0u32, l129)?;
    ops::i32_store(vm, 0, l135, 4u32, l133)?;
    ops::i32_store8(vm, 0, l135, 8u32, l134)?;
    l136 = l135;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l136);
    }

    #[inline(never)]
    pub fn f_8704edd364ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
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
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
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
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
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
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i64 = 0i64;
    let mut l254: i64 = 0i64;
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i64 = 0i64;
    let mut l260: i64 = 0i64;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i64 = 0i64;
    let mut l307: i64 = 0i64;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i64 = 0i64;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i64 = 0i64;
    let mut l348: i64 = 0i64;
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i64 = 0i64;
    let mut l380: i64 = 0i64;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i64 = 0i64;
    let mut l386: i64 = 0i64;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i32 = 0i32;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i64 = 0i64;
    let mut l404: i64 = 0i64;
    let mut l405: i64 = 0i64;
    let mut l406: i64 = 0i64;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i64 = 0i64;
    let mut l410: i64 = 0i64;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i64 = 0i64;
    let mut l425: i64 = 0i64;
    let mut l426: i64 = 0i64;
    let mut l427: i64 = 0i64;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i64 = 0i64;
    let mut l431: i64 = 0i64;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i64 = 0i64;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i64 = 0i64;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i64 = 0i64;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i64 = 0i64;
    let mut l482: i64 = 0i64;
    let mut l483: i64 = 0i64;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i64 = 0i64;
    let mut l487: i64 = 0i64;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i64 = 0i64;
    let mut l502: i64 = 0i64;
    let mut l503: i64 = 0i64;
    let mut l504: i64 = 0i64;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i64 = 0i64;
    let mut l508: i64 = 0i64;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i64 = 0i64;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i64 = 0i64;
    let mut l529: i64 = 0i64;
    let mut l530: i64 = 0i64;
    let mut l531: i64 = 0i64;
    let mut l532: i32 = 0i32;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i64 = 0i64;
    let mut l543: i64 = 0i64;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i64 = 0i64;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i32 = 0i32;
    let mut l575: i32 = 0i32;
    let mut l576: i32 = 0i32;
    let mut l577: i32 = 0i32;
    let mut l578: i64 = 0i64;
    let mut l579: i64 = 0i64;
    let mut l580: i64 = 0i64;
    let mut l581: i64 = 0i64;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i64 = 0i64;
    let mut l585: i64 = 0i64;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i32 = 0i32;
    let mut l594: i32 = 0i32;
    let mut l595: i64 = 0i64;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i64 = 0i64;
    let mut l604: i64 = 0i64;
    let mut l605: i64 = 0i64;
    let mut l606: i64 = 0i64;
    let mut l607: i32 = 0i32;
    let mut l608: i32 = 0i32;
    let mut l609: i64 = 0i64;
    let mut l610: i64 = 0i64;
    let mut l611: i32 = 0i32;
    let mut l612: i32 = 0i32;
    let mut l613: i32 = 0i32;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i32 = 0i32;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i32 = 0i32;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i32 = 0i32;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i32 = 0i32;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i32 = 0i32;
    let mut l629: i64 = 0i64;
    let mut l630: i64 = 0i64;
    let mut l631: i64 = 0i64;
    let mut l632: i64 = 0i64;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i64 = 0i64;
    let mut l636: i64 = 0i64;
    let mut l637: i32 = 0i32;
    let mut l638: i32 = 0i32;
    let mut l639: i32 = 0i32;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i64 = 0i64;
    let mut l647: i32 = 0i32;
    let mut l648: i32 = 0i32;
    let mut l649: i32 = 0i32;
    let mut l650: i32 = 0i32;
    let mut l651: i32 = 0i32;
    let mut l652: i64 = 0i64;
    let mut l653: i64 = 0i64;
    let mut l654: i64 = 0i64;
    let mut l655: i64 = 0i64;
    let mut l656: i32 = 0i32;
    let mut l657: i32 = 0i32;
    let mut l658: i64 = 0i64;
    let mut l659: i64 = 0i64;
    let mut l660: i32 = 0i32;
    let mut l661: i32 = 0i32;
    let mut l662: i32 = 0i32;
    let mut l663: i32 = 0i32;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i32 = 0i32;
    let mut l669: i32 = 0i32;
    let mut l670: i32 = 0i32;
    let mut l671: i32 = 0i32;
    let mut l672: i64 = 0i64;
    let mut l673: i64 = 0i64;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i64 = 0i64;
    let mut l681: i64 = 0i64;
    let mut l682: i64 = 0i64;
    let mut l683: i64 = 0i64;
    let mut l684: i32 = 0i32;
    let mut l685: i32 = 0i32;
    let mut l686: i64 = 0i64;
    let mut l687: i64 = 0i64;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i32 = 0i32;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i32 = 0i32;
    let mut l695: i32 = 0i32;
    let mut l696: i32 = 0i32;
    let mut l697: i64 = 0i64;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i32 = 0i32;
    let mut l701: i32 = 0i32;
    let mut l702: i32 = 0i32;
    let mut l703: i32 = 0i32;
    let mut l704: i64 = 0i64;
    let mut l705: i64 = 0i64;
    let mut l706: i32 = 0i32;
    let mut l707: i32 = 0i32;
    let mut l708: i32 = 0i32;
    let mut l709: i32 = 0i32;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i64 = 0i64;
    let mut l720: i64 = 0i64;
    let mut l721: i64 = 0i64;
    let mut l722: i64 = 0i64;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i64 = 0i64;
    let mut l726: i64 = 0i64;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i32 = 0i32;
    let mut l735: i32 = 0i32;
    let mut l736: i64 = 0i64;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i32 = 0i32;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i32 = 0i32;
    let mut l745: i64 = 0i64;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i32 = 0i32;
    let mut l749: i32 = 0i32;
    let mut l750: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            l6 = 0i32;
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            l10 = 0i64;
            l11 = 0i64;
            l12 = 0i64;
            l13 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            l16 = 0i64;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l6)?;
            ops::i32_store8(vm, 0, l25, 4u32, l7)?;
            ops::i32_store(vm, 0, l25, 8u32, l8)?;
            ops::i32_store(vm, 0, l25, 12u32, l9)?;
            ops::i64_store(vm, 0, l25, 16u32, l10)?;
            ops::i64_store(vm, 0, l25, 24u32, l11)?;
            ops::i32_store(vm, 0, l25, 32u32, l15)?;
            ops::i32_store(vm, 0, l25, 36u32, l19)?;
            ops::i32_store(vm, 0, l25, 40u32, l24)?;
            l26 = l25;
            l27 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l5)?;
            ops::i32_store(vm, 0, l31, 4u32, l29)?;
            ops::i32_store8(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
    l33 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    'blk_2: {
        if ops::i32_eq(l33, s_i32_1) != 0 {
            l34 = 0i32;
            l35 = 0i32;
            l36 = 0i32;
            l37 = 0i32;
            l38 = 0i32;
            l39 = 0i64;
            l40 = 0i64;
            l41 = 0i64;
            l42 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            l45 = 0i64;
            l46 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i64_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l49)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l35)?;
            ops::i32_store8(vm, 0, l54, 4u32, l36)?;
            ops::i32_store(vm, 0, l54, 8u32, l37)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l54, 12u32, l38)?;
            ops::i64_store(vm, 0, l54, 16u32, l39)?;
            ops::i64_store(vm, 0, l54, 24u32, l40)?;
            ops::i32_store(vm, 0, l54, 32u32, l44)?;
            ops::i32_store(vm, 0, l54, 36u32, l48)?;
            ops::i32_store(vm, 0, l54, 40u32, l53)?;
            l55 = l54;
            l56 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            l59 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l60 = s_i32_0;
            ops::i32_store8(vm, 0, l60, 0u32, l34)?;
            ops::i32_store(vm, 0, l60, 4u32, l58)?;
            ops::i32_store8(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l61);
        } else {
        }
    }
    l3 = ops::i64_add(l3, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    l62 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_3: {
        if l62 != 0 {
            l3 = ops::i64_add(l3, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l63 = ops::i64_extend_i32_u(s_i32_0);
    l65 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    l67 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l68 = s_i32_0;
    ops::i32_store8(vm, 0, l68, 0u32, l65)?;
    ops::i32_store(vm, 0, l68, 4u32, l67)?;
    l64 = l68;
    l69 = 0i64;
    l70 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l3, l63) != 0 {
                    s_i32_0 = ops::i32_eqz(l70);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l70 = 1i32;
                } else {
                    l71 = l0;
                    l72 = l3;
                    s_i32_1 = ops::i32_load(vm, 0, l71, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l72, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l73 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l71, l72, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                            ops::i32_store(vm, 0, l75, 4u32, l74)?;
                            s_i32_0 = l75;
                        } else {
                            l76 = 0i32;
                            l77 = 0i64;
                            l78 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l76)?;
                            ops::i32_store(vm, 0, l81, 4u32, l80)?;
                            s_i32_0 = l81;
                        }
                    }
                    l82 = s_i32_0;
                    l83 = 6i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l84 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                            l85 = s_i32_0;
                            l86 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store8(vm, 0, l87, 0u32, l84)?;
                            ops::i32_store(vm, 0, l87, 4u32, l85)?;
                            ops::i32_store8(vm, 0, l87, 8u32, l86)?;
                            s_i32_0 = l87;
                        } else {
                            l88 = 0i32;
                            l89 = 0i64;
                            l90 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i64_store(vm, 0, l91, 0u32, l89)?;
                            ops::i64_store(vm, 0, l91, 8u32, l90)?;
                            l92 = l91;
                            l93 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store8(vm, 0, l94, 0u32, l88)?;
                            ops::i32_store(vm, 0, l94, 4u32, l92)?;
                            ops::i32_store8(vm, 0, l94, 8u32, l93)?;
                            s_i32_0 = l94;
                        }
                    }
                    l95 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l96 = 0i32;
                            l97 = 0i32;
                            l98 = 0i32;
                            l99 = 0i32;
                            l100 = 0i32;
                            l101 = 0i64;
                            l102 = 0i64;
                            l103 = 0i64;
                            l104 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i64_store(vm, 0, l105, 0u32, l103)?;
                            ops::i64_store(vm, 0, l105, 8u32, l104)?;
                            l106 = l105;
                            l107 = 0i64;
                            l108 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l109 = s_i32_0;
                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                            l110 = l109;
                            l111 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            l113 = l112;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l111)?;
                            ops::i32_store(vm, 0, l114, 4u32, l113)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store(vm, 0, l116, 0u32, l97)?;
                            ops::i32_store8(vm, 0, l116, 4u32, l98)?;
                            ops::i32_store(vm, 0, l116, 8u32, l99)?;
                            ops::i32_store(vm, 0, l116, 12u32, l100)?;
                            ops::i64_store(vm, 0, l116, 16u32, l101)?;
                            ops::i64_store(vm, 0, l116, 24u32, l102)?;
                            ops::i32_store(vm, 0, l116, 32u32, l106)?;
                            ops::i32_store(vm, 0, l116, 36u32, l110)?;
                            ops::i32_store(vm, 0, l116, 40u32, l115)?;
                            l117 = l116;
                            l118 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, l117)?;
                            ops::i64_store(vm, 0, l119, 8u32, l118)?;
                            l120 = l119;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 8u32)?;
                            l121 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store8(vm, 0, l122, 0u32, l96)?;
                            ops::i32_store(vm, 0, l122, 4u32, l120)?;
                            ops::i32_store8(vm, 0, l122, 8u32, l121)?;
                            l123 = l122;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l123);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                    l124 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l124, host)?;
                    l125 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l126 = 0i32;
                            l127 = 0i32;
                            l128 = 0i32;
                            l129 = 0i32;
                            vm.deduct_1(host)?;
                            l130 = 0i32;
                            l131 = 0i64;
                            l132 = 0i64;
                            l133 = 0i64;
                            l134 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l135 = s_i32_0;
                            ops::i64_store(vm, 0, l135, 0u32, l133)?;
                            ops::i64_store(vm, 0, l135, 8u32, l134)?;
                            l136 = l135;
                            l137 = 0i64;
                            l138 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l139 = s_i32_0;
                            ops::i64_store(vm, 0, l139, 0u32, l137)?;
                            ops::i64_store(vm, 0, l139, 8u32, l138)?;
                            l140 = l139;
                            l141 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                            l143 = l142;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l144 = s_i32_0;
                            ops::i32_store8(vm, 0, l144, 0u32, l141)?;
                            ops::i32_store(vm, 0, l144, 4u32, l143)?;
                            l145 = l144;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l146 = s_i32_0;
                            ops::i32_store(vm, 0, l146, 0u32, l127)?;
                            ops::i32_store8(vm, 0, l146, 4u32, l128)?;
                            ops::i32_store(vm, 0, l146, 8u32, l129)?;
                            ops::i32_store(vm, 0, l146, 12u32, l130)?;
                            ops::i64_store(vm, 0, l146, 16u32, l131)?;
                            ops::i64_store(vm, 0, l146, 24u32, l132)?;
                            ops::i32_store(vm, 0, l146, 32u32, l136)?;
                            ops::i32_store(vm, 0, l146, 36u32, l140)?;
                            ops::i32_store(vm, 0, l146, 40u32, l145)?;
                            l147 = l146;
                            l148 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l149 = s_i32_0;
                            ops::i32_store(vm, 0, l149, 0u32, l147)?;
                            ops::i64_store(vm, 0, l149, 8u32, l148)?;
                            l150 = l149;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 2u32)?;
                            l151 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l152 = s_i32_0;
                            ops::i32_store8(vm, 0, l152, 0u32, l126)?;
                            ops::i32_store(vm, 0, l152, 4u32, l150)?;
                            ops::i32_store8(vm, 0, l152, 8u32, l151)?;
                            l153 = l152;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l153);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 1u32)?;
                    l154 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l154, 64i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l155 = 0i32;
                            vm.deduct_1(host)?;
                            l156 = 0i32;
                            l157 = 0i32;
                            l158 = 0i32;
                            l159 = 0i32;
                            l160 = 0i64;
                            l161 = 0i64;
                            l162 = 0i64;
                            l163 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l164 = s_i32_0;
                            ops::i64_store(vm, 0, l164, 0u32, l162)?;
                            ops::i64_store(vm, 0, l164, 8u32, l163)?;
                            l165 = l164;
                            l166 = 0i64;
                            l167 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l168 = s_i32_0;
                            ops::i64_store(vm, 0, l168, 0u32, l166)?;
                            ops::i64_store(vm, 0, l168, 8u32, l167)?;
                            l169 = l168;
                            l170 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l171 = s_i32_0;
                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                            l172 = l171;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store8(vm, 0, l173, 0u32, l170)?;
                            ops::i32_store(vm, 0, l173, 4u32, l172)?;
                            l174 = l173;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l175 = s_i32_0;
                            ops::i32_store(vm, 0, l175, 0u32, l156)?;
                            ops::i32_store8(vm, 0, l175, 4u32, l157)?;
                            ops::i32_store(vm, 0, l175, 8u32, l158)?;
                            ops::i32_store(vm, 0, l175, 12u32, l159)?;
                            ops::i64_store(vm, 0, l175, 16u32, l160)?;
                            ops::i64_store(vm, 0, l175, 24u32, l161)?;
                            ops::i32_store(vm, 0, l175, 32u32, l165)?;
                            ops::i32_store(vm, 0, l175, 36u32, l169)?;
                            ops::i32_store(vm, 0, l175, 40u32, l174)?;
                            l176 = l175;
                            l177 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l178 = s_i32_0;
                            ops::i32_store(vm, 0, l178, 0u32, l176)?;
                            ops::i64_store(vm, 0, l178, 8u32, l177)?;
                            l179 = l178;
                            l180 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l181 = s_i32_0;
                            ops::i32_store8(vm, 0, l181, 0u32, l155)?;
                            ops::i32_store(vm, 0, l181, 4u32, l179)?;
                            ops::i32_store8(vm, 0, l181, 8u32, l180)?;
                            l182 = l181;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l182);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    l183 = 0i32;
                    l184 = 64i32;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l185 = s_i32_1;
                    ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                    ops::i32_store(vm, 0, l185, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l185, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l185, 16u32, l184)?;
                    l186 = l185;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l187 = s_i32_1;
                    ops::i32_store8(vm, 0, l187, 0u32, l183)?;
                    ops::i32_store(vm, 0, l187, 4u32, l186)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l64, l187, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l154, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                    l64 = s_i32_0;
                    l69 = ops::i64_add(l69, 1i64);
                    l3 = ops::i64_add(l3, 1i64);
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_13: {
        if ops::i32_eqz(l70) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i64_eq(l69, 0i64);
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l188 = 0i32;
            l189 = 0i32;
            l190 = 0i32;
            l191 = 0i32;
            l192 = 0i32;
            l193 = 0i64;
            l194 = 0i64;
            l195 = 0i64;
            l196 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l197 = s_i32_0;
            ops::i64_store(vm, 0, l197, 0u32, l195)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l197, 8u32, l196)?;
            l198 = l197;
            l199 = 0i64;
            l200 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l201 = s_i32_0;
            ops::i64_store(vm, 0, l201, 0u32, l199)?;
            ops::i64_store(vm, 0, l201, 8u32, l200)?;
            l202 = l201;
            l203 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l204 = s_i32_0;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            l205 = l204;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l206 = s_i32_0;
            ops::i32_store8(vm, 0, l206, 0u32, l203)?;
            ops::i32_store(vm, 0, l206, 4u32, l205)?;
            l207 = l206;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l208 = s_i32_0;
            ops::i32_store(vm, 0, l208, 0u32, l189)?;
            ops::i32_store8(vm, 0, l208, 4u32, l190)?;
            ops::i32_store(vm, 0, l208, 8u32, l191)?;
            ops::i32_store(vm, 0, l208, 12u32, l192)?;
            ops::i64_store(vm, 0, l208, 16u32, l193)?;
            ops::i64_store(vm, 0, l208, 24u32, l194)?;
            ops::i32_store(vm, 0, l208, 32u32, l198)?;
            ops::i32_store(vm, 0, l208, 36u32, l202)?;
            ops::i32_store(vm, 0, l208, 40u32, l207)?;
            l209 = l208;
            l210 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, l209)?;
            ops::i64_store(vm, 0, l211, 8u32, l210)?;
            l212 = l211;
            l213 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l214 = s_i32_0;
            ops::i32_store8(vm, 0, l214, 0u32, l188)?;
            ops::i32_store(vm, 0, l214, 4u32, l212)?;
            ops::i32_store8(vm, 0, l214, 8u32, l213)?;
            l215 = l214;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l215);
        } else {
        }
    }
    'blk_15: {
        if l62 != 0 {
            l216 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l217 = s_i32_1;
            ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
            ops::i32_store(vm, 0, l217, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l217, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
            l218 = l217;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l219 = s_i32_1;
            ops::i32_store8(vm, 0, l219, 0u32, l216)?;
            ops::i32_store(vm, 0, l219, 4u32, l218)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l64, l219, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l220 = 0i32;
            l221 = 0i32;
            l222 = 0i32;
            l223 = 0i32;
            l224 = 0i32;
            l225 = 0i64;
            l226 = 0i64;
            l227 = 0i64;
            l228 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l229 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l229, 0u32, l227)?;
            ops::i64_store(vm, 0, l229, 8u32, l228)?;
            l230 = l229;
            l231 = 0i64;
            l232 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l233 = s_i32_0;
            ops::i64_store(vm, 0, l233, 0u32, l231)?;
            ops::i64_store(vm, 0, l233, 8u32, l232)?;
            l234 = l233;
            l235 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l236 = s_i32_0;
            ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
            ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
            l237 = l236;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l238 = s_i32_0;
            ops::i32_store8(vm, 0, l238, 0u32, l235)?;
            ops::i32_store(vm, 0, l238, 4u32, l237)?;
            l239 = l238;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l240 = s_i32_0;
            ops::i32_store(vm, 0, l240, 0u32, l221)?;
            ops::i32_store8(vm, 0, l240, 4u32, l222)?;
            ops::i32_store(vm, 0, l240, 8u32, l223)?;
            ops::i32_store(vm, 0, l240, 12u32, l224)?;
            ops::i64_store(vm, 0, l240, 16u32, l225)?;
            ops::i64_store(vm, 0, l240, 24u32, l226)?;
            ops::i32_store(vm, 0, l240, 32u32, l230)?;
            ops::i32_store(vm, 0, l240, 36u32, l234)?;
            ops::i32_store(vm, 0, l240, 40u32, l239)?;
            l241 = l240;
            l242 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l243 = s_i32_0;
            ops::i32_store(vm, 0, l243, 0u32, l241)?;
            ops::i64_store(vm, 0, l243, 8u32, l242)?;
            l244 = l243;
            l245 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l246 = s_i32_0;
            ops::i32_store8(vm, 0, l246, 0u32, l220)?;
            ops::i32_store(vm, 0, l246, 4u32, l244)?;
            ops::i32_store8(vm, 0, l246, 8u32, l245)?;
            l247 = l246;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l247);
        } else {
        }
    }
    'blk_17: {
        if l62 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l64, host)?;
        } else {
            s_i32_0 = l64;
        }
    }
    l248 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
    'blk_18: {
        if ops::i32_eq(l33, s_i32_1) != 0 {
            l249 = 7i32;
            l250 = 0i32;
            l251 = 0i32;
            l252 = 0i32;
            l253 = 0i64;
            vm.deduct_1(host)?;
            l254 = 0i64;
            l255 = 0i64;
            l256 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l257 = s_i32_0;
            ops::i64_store(vm, 0, l257, 0u32, l255)?;
            ops::i64_store(vm, 0, l257, 8u32, l256)?;
            l258 = l257;
            l259 = 0i64;
            l260 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l261 = s_i32_0;
            ops::i64_store(vm, 0, l261, 0u32, l259)?;
            ops::i64_store(vm, 0, l261, 8u32, l260)?;
            l262 = l261;
            l263 = l248;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l264 = s_i32_0;
            ops::i32_store(vm, 0, l264, 0u32, l249)?;
            ops::i32_store8(vm, 0, l264, 4u32, l250)?;
            ops::i32_store(vm, 0, l264, 8u32, l251)?;
            ops::i32_store(vm, 0, l264, 12u32, l252)?;
            ops::i64_store(vm, 0, l264, 16u32, l253)?;
            ops::i64_store(vm, 0, l264, 24u32, l254)?;
            ops::i32_store(vm, 0, l264, 32u32, l258)?;
            ops::i32_store(vm, 0, l264, 36u32, l262)?;
            ops::i32_store(vm, 0, l264, 40u32, l263)?;
            s_i32_0 = l264;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
            'blk_19: {
                if ops::i32_eq(l33, s_i32_1) != 0 {
                    'blk_20: {
                        if l62 != 0 {
                            l265 = 0i32;
                            l266 = 0i32;
                            vm.deduct_1(host)?;
                            l267 = 0i32;
                            l268 = 0i32;
                            l269 = 0i32;
                            l270 = 0i64;
                            l271 = 0i64;
                            l272 = 0i64;
                            l273 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l274 = s_i32_0;
                            ops::i64_store(vm, 0, l274, 0u32, l272)?;
                            ops::i64_store(vm, 0, l274, 8u32, l273)?;
                            l275 = l274;
                            l276 = 0i64;
                            l277 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l278 = s_i32_0;
                            ops::i64_store(vm, 0, l278, 0u32, l276)?;
                            ops::i64_store(vm, 0, l278, 8u32, l277)?;
                            l279 = l278;
                            l280 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l281 = s_i32_0;
                            ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
                            ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
                            l282 = l281;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l283 = s_i32_0;
                            ops::i32_store8(vm, 0, l283, 0u32, l280)?;
                            ops::i32_store(vm, 0, l283, 4u32, l282)?;
                            l284 = l283;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l285 = s_i32_0;
                            ops::i32_store(vm, 0, l285, 0u32, l266)?;
                            ops::i32_store8(vm, 0, l285, 4u32, l267)?;
                            ops::i32_store(vm, 0, l285, 8u32, l268)?;
                            ops::i32_store(vm, 0, l285, 12u32, l269)?;
                            ops::i64_store(vm, 0, l285, 16u32, l270)?;
                            ops::i64_store(vm, 0, l285, 24u32, l271)?;
                            ops::i32_store(vm, 0, l285, 32u32, l275)?;
                            ops::i32_store(vm, 0, l285, 36u32, l279)?;
                            ops::i32_store(vm, 0, l285, 40u32, l284)?;
                            l286 = l285;
                            l287 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l288 = s_i32_0;
                            ops::i32_store(vm, 0, l288, 0u32, l286)?;
                            ops::i64_store(vm, 0, l288, 8u32, l287)?;
                            l289 = l288;
                            l290 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l291 = s_i32_0;
                            ops::i32_store8(vm, 0, l291, 0u32, l265)?;
                            ops::i32_store(vm, 0, l291, 4u32, l289)?;
                            ops::i32_store8(vm, 0, l291, 8u32, l290)?;
                            l292 = l291;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l292);
                        } else {
                        }
                    }
                    l293 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l248, host)?;
                    vm.deduct_1(host)?;
                    l294 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l294, 0u32)?;
                    'blk_21: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l295 = 0i32;
                            l296 = 0i32;
                            l297 = 0i32;
                            l298 = 0i32;
                            l299 = 0i32;
                            l300 = 0i64;
                            l301 = 0i64;
                            l302 = 0i64;
                            l303 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l304 = s_i32_0;
                            ops::i64_store(vm, 0, l304, 0u32, l302)?;
                            ops::i64_store(vm, 0, l304, 8u32, l303)?;
                            l305 = l304;
                            l306 = 0i64;
                            l307 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l308 = s_i32_0;
                            ops::i64_store(vm, 0, l308, 0u32, l306)?;
                            ops::i64_store(vm, 0, l308, 8u32, l307)?;
                            l309 = l308;
                            l310 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l311 = s_i32_0;
                            ops::i32_store(vm, 0, l311, 0u32, ops::i32_add(l311, 16i32))?;
                            ops::i32_store(vm, 0, l311, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l311, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l311, 12u32, 1i32)?;
                            l312 = l311;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l313 = s_i32_0;
                            ops::i32_store8(vm, 0, l313, 0u32, l310)?;
                            ops::i32_store(vm, 0, l313, 4u32, l312)?;
                            l314 = l313;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l315 = s_i32_0;
                            ops::i32_store(vm, 0, l315, 0u32, l296)?;
                            ops::i32_store8(vm, 0, l315, 4u32, l297)?;
                            ops::i32_store(vm, 0, l315, 8u32, l298)?;
                            ops::i32_store(vm, 0, l315, 12u32, l299)?;
                            ops::i64_store(vm, 0, l315, 16u32, l300)?;
                            ops::i64_store(vm, 0, l315, 24u32, l301)?;
                            ops::i32_store(vm, 0, l315, 32u32, l305)?;
                            ops::i32_store(vm, 0, l315, 36u32, l309)?;
                            ops::i32_store(vm, 0, l315, 40u32, l314)?;
                            l316 = l315;
                            l317 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l318 = s_i32_0;
                            ops::i32_store(vm, 0, l318, 0u32, l316)?;
                            ops::i64_store(vm, 0, l318, 8u32, l317)?;
                            l319 = l318;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l294, 2u32)?;
                            l320 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l321 = s_i32_0;
                            ops::i32_store8(vm, 0, l321, 0u32, l295)?;
                            ops::i32_store(vm, 0, l321, 4u32, l319)?;
                            ops::i32_store8(vm, 0, l321, 8u32, l320)?;
                            l322 = l321;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l322);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l294, 1u32)?;
                    l323 = s_i32_0;
                    l324 = 0i32;
                    l325 = 0i32;
                    l326 = 0i64;
                    l327 = 0i64;
                    l328 = 0i64;
                    l329 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l330 = s_i32_0;
                    ops::i64_store(vm, 0, l330, 0u32, l328)?;
                    ops::i64_store(vm, 0, l330, 8u32, l329)?;
                    l331 = l330;
                    l332 = 0i64;
                    l333 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l334 = s_i32_0;
                    ops::i64_store(vm, 0, l334, 0u32, l332)?;
                    ops::i64_store(vm, 0, l334, 8u32, l333)?;
                    l335 = l334;
                    l336 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l337 = s_i32_0;
                    ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
                    ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
                    l338 = l337;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l339 = s_i32_0;
                    ops::i32_store8(vm, 0, l339, 0u32, l336)?;
                    ops::i32_store(vm, 0, l339, 4u32, l338)?;
                    l340 = l339;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l341 = s_i32_0;
                    ops::i32_store(vm, 0, l341, 0u32, l293)?;
                    ops::i32_store8(vm, 0, l341, 4u32, l323)?;
                    ops::i32_store(vm, 0, l341, 8u32, l324)?;
                    ops::i32_store(vm, 0, l341, 12u32, l325)?;
                    ops::i64_store(vm, 0, l341, 16u32, l326)?;
                    ops::i64_store(vm, 0, l341, 24u32, l327)?;
                    ops::i32_store(vm, 0, l341, 32u32, l331)?;
                    ops::i32_store(vm, 0, l341, 36u32, l335)?;
                    ops::i32_store(vm, 0, l341, 40u32, l340)?;
                    s_i32_0 = l341;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                    'blk_22: {
                        if ops::i32_eq(l33, s_i32_1) != 0 {
                            vm.deduct_1(host)?;
                            'blk_23: {
                                if l62 != 0 {
                                    l342 = 0i32;
                                    l343 = 0i32;
                                    l344 = 0i32;
                                    l345 = 0i32;
                                    l346 = 0i32;
                                    l347 = 0i64;
                                    l348 = 0i64;
                                    l349 = 0i64;
                                    l350 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l351 = s_i32_0;
                                    ops::i64_store(vm, 0, l351, 0u32, l349)?;
                                    ops::i64_store(vm, 0, l351, 8u32, l350)?;
                                    l352 = l351;
                                    l353 = 0i64;
                                    l354 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l355 = s_i32_0;
                                    ops::i64_store(vm, 0, l355, 0u32, l353)?;
                                    ops::i64_store(vm, 0, l355, 8u32, l354)?;
                                    l356 = l355;
                                    l357 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l358 = s_i32_0;
                                    ops::i32_store(vm, 0, l358, 0u32, ops::i32_add(l358, 16i32))?;
                                    ops::i32_store(vm, 0, l358, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l358, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l358, 12u32, 1i32)?;
                                    l359 = l358;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l360 = s_i32_0;
                                    ops::i32_store8(vm, 0, l360, 0u32, l357)?;
                                    ops::i32_store(vm, 0, l360, 4u32, l359)?;
                                    l361 = l360;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                    l362 = s_i32_0;
                                    ops::i32_store(vm, 0, l362, 0u32, l343)?;
                                    ops::i32_store8(vm, 0, l362, 4u32, l344)?;
                                    ops::i32_store(vm, 0, l362, 8u32, l345)?;
                                    ops::i32_store(vm, 0, l362, 12u32, l346)?;
                                    ops::i64_store(vm, 0, l362, 16u32, l347)?;
                                    ops::i64_store(vm, 0, l362, 24u32, l348)?;
                                    ops::i32_store(vm, 0, l362, 32u32, l352)?;
                                    ops::i32_store(vm, 0, l362, 36u32, l356)?;
                                    ops::i32_store(vm, 0, l362, 40u32, l361)?;
                                    l363 = l362;
                                    l364 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l365 = s_i32_0;
                                    ops::i32_store(vm, 0, l365, 0u32, l363)?;
                                    ops::i64_store(vm, 0, l365, 8u32, l364)?;
                                    l366 = l365;
                                    l367 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l368 = s_i32_0;
                                    ops::i32_store8(vm, 0, l368, 0u32, l342)?;
                                    ops::i32_store(vm, 0, l368, 4u32, l366)?;
                                    ops::i32_store8(vm, 0, l368, 8u32, l367)?;
                                    l369 = l368;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l369);
                                } else {
                                }
                            }
                            l370 = 2i32;
                            l371 = 0i32;
                            l372 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l248, host)?;
                            l373 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l373, 0u32)?;
                            'blk_24: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l374 = 0i32;
                                    l375 = 0i32;
                                    l376 = 0i32;
                                    l377 = 0i32;
                                    l378 = 0i32;
                                    l379 = 0i64;
                                    l380 = 0i64;
                                    l381 = 0i64;
                                    l382 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l383 = s_i32_0;
                                    ops::i64_store(vm, 0, l383, 0u32, l381)?;
                                    ops::i64_store(vm, 0, l383, 8u32, l382)?;
                                    l384 = l383;
                                    l385 = 0i64;
                                    l386 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l387 = s_i32_0;
                                    ops::i64_store(vm, 0, l387, 0u32, l385)?;
                                    ops::i64_store(vm, 0, l387, 8u32, l386)?;
                                    l388 = l387;
                                    l389 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l390 = s_i32_0;
                                    ops::i32_store(vm, 0, l390, 0u32, ops::i32_add(l390, 16i32))?;
                                    ops::i32_store(vm, 0, l390, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l390, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l390, 12u32, 1i32)?;
                                    l391 = l390;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l392 = s_i32_0;
                                    ops::i32_store8(vm, 0, l392, 0u32, l389)?;
                                    ops::i32_store(vm, 0, l392, 4u32, l391)?;
                                    l393 = l392;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                    l394 = s_i32_0;
                                    ops::i32_store(vm, 0, l394, 0u32, l375)?;
                                    ops::i32_store8(vm, 0, l394, 4u32, l376)?;
                                    ops::i32_store(vm, 0, l394, 8u32, l377)?;
                                    ops::i32_store(vm, 0, l394, 12u32, l378)?;
                                    ops::i64_store(vm, 0, l394, 16u32, l379)?;
                                    ops::i64_store(vm, 0, l394, 24u32, l380)?;
                                    ops::i32_store(vm, 0, l394, 32u32, l384)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l394, 36u32, l388)?;
                                    ops::i32_store(vm, 0, l394, 40u32, l393)?;
                                    l395 = l394;
                                    l396 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l397 = s_i32_0;
                                    ops::i32_store(vm, 0, l397, 0u32, l395)?;
                                    ops::i64_store(vm, 0, l397, 8u32, l396)?;
                                    l398 = l397;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l373, 8u32)?;
                                    l399 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l400 = s_i32_0;
                                    ops::i32_store8(vm, 0, l400, 0u32, l374)?;
                                    ops::i32_store(vm, 0, l400, 4u32, l398)?;
                                    ops::i32_store8(vm, 0, l400, 8u32, l399)?;
                                    l401 = l400;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l401);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l373, 4u32)?;
                            l402 = s_i32_0;
                            l403 = 0i64;
                            l404 = 0i64;
                            l405 = 0i64;
                            l406 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l407 = s_i32_0;
                            ops::i64_store(vm, 0, l407, 0u32, l405)?;
                            ops::i64_store(vm, 0, l407, 8u32, l406)?;
                            l408 = l407;
                            l409 = 0i64;
                            l410 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l411 = s_i32_0;
                            ops::i64_store(vm, 0, l411, 0u32, l409)?;
                            ops::i64_store(vm, 0, l411, 8u32, l410)?;
                            l412 = l411;
                            l413 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l414 = s_i32_0;
                            ops::i32_store(vm, 0, l414, 0u32, ops::i32_add(l414, 16i32))?;
                            ops::i32_store(vm, 0, l414, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l414, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l414, 12u32, 1i32)?;
                            l415 = l414;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l416 = s_i32_0;
                            ops::i32_store8(vm, 0, l416, 0u32, l413)?;
                            ops::i32_store(vm, 0, l416, 4u32, l415)?;
                            l417 = l416;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l418 = s_i32_0;
                            ops::i32_store(vm, 0, l418, 0u32, l370)?;
                            ops::i32_store8(vm, 0, l418, 4u32, l371)?;
                            ops::i32_store(vm, 0, l418, 8u32, l372)?;
                            ops::i32_store(vm, 0, l418, 12u32, l402)?;
                            ops::i64_store(vm, 0, l418, 16u32, l403)?;
                            ops::i64_store(vm, 0, l418, 24u32, l404)?;
                            ops::i32_store(vm, 0, l418, 32u32, l408)?;
                            ops::i32_store(vm, 0, l418, 36u32, l412)?;
                            ops::i32_store(vm, 0, l418, 40u32, l417)?;
                            s_i32_0 = l418;
                        } else {
                            vm.deduct_1(host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                            'blk_25: {
                                if ops::i32_eq(l33, s_i32_1) != 0 {
                                    'blk_26: {
                                        if l62 != 0 {
                                            l419 = 0i32;
                                            l420 = 0i32;
                                            l421 = 0i32;
                                            l422 = 0i32;
                                            l423 = 0i32;
                                            l424 = 0i64;
                                            l425 = 0i64;
                                            l426 = 0i64;
                                            l427 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l428 = s_i32_0;
                                            ops::i64_store(vm, 0, l428, 0u32, l426)?;
                                            ops::i64_store(vm, 0, l428, 8u32, l427)?;
                                            l429 = l428;
                                            l430 = 0i64;
                                            l431 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l432 = s_i32_0;
                                            ops::i64_store(vm, 0, l432, 0u32, l430)?;
                                            ops::i64_store(vm, 0, l432, 8u32, l431)?;
                                            l433 = l432;
                                            l434 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l435 = s_i32_0;
                                            ops::i32_store(vm, 0, l435, 0u32, ops::i32_add(l435, 16i32))?;
                                            ops::i32_store(vm, 0, l435, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l435, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l435, 12u32, 1i32)?;
                                            l436 = l435;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l437 = s_i32_0;
                                            ops::i32_store8(vm, 0, l437, 0u32, l434)?;
                                            ops::i32_store(vm, 0, l437, 4u32, l436)?;
                                            l438 = l437;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                            l439 = s_i32_0;
                                            ops::i32_store(vm, 0, l439, 0u32, l420)?;
                                            ops::i32_store8(vm, 0, l439, 4u32, l421)?;
                                            ops::i32_store(vm, 0, l439, 8u32, l422)?;
                                            ops::i32_store(vm, 0, l439, 12u32, l423)?;
                                            ops::i64_store(vm, 0, l439, 16u32, l424)?;
                                            ops::i64_store(vm, 0, l439, 24u32, l425)?;
                                            ops::i32_store(vm, 0, l439, 32u32, l429)?;
                                            ops::i32_store(vm, 0, l439, 36u32, l433)?;
                                            ops::i32_store(vm, 0, l439, 40u32, l438)?;
                                            l440 = l439;
                                            l441 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l442 = s_i32_0;
                                            ops::i32_store(vm, 0, l442, 0u32, l440)?;
                                            ops::i64_store(vm, 0, l442, 8u32, l441)?;
                                            l443 = l442;
                                            l444 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l445 = s_i32_0;
                                            ops::i32_store8(vm, 0, l445, 0u32, l419)?;
                                            ops::i32_store(vm, 0, l445, 4u32, l443)?;
                                            ops::i32_store8(vm, 0, l445, 8u32, l444)?;
                                            l446 = l445;
                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                            return Ok(l446);
                                        } else {
                                        }
                                    }
                                    l447 = 4i32;
                                    l448 = 0i32;
                                    l449 = 0i32;
                                    l450 = 0i32;
                                    l451 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l248, host)?;
                                    l452 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l452, 0u32)?;
                                    'blk_27: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l453 = 0i32;
                                            l454 = 0i32;
                                            l455 = 0i32;
                                            l456 = 0i32;
                                            l457 = 0i32;
                                            l458 = 0i64;
                                            l459 = 0i64;
                                            l460 = 0i64;
                                            l461 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l462 = s_i32_0;
                                            ops::i64_store(vm, 0, l462, 0u32, l460)?;
                                            ops::i64_store(vm, 0, l462, 8u32, l461)?;
                                            l463 = l462;
                                            l464 = 0i64;
                                            l465 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l466 = s_i32_0;
                                            ops::i64_store(vm, 0, l466, 0u32, l464)?;
                                            ops::i64_store(vm, 0, l466, 8u32, l465)?;
                                            l467 = l466;
                                            l468 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l469 = s_i32_0;
                                            ops::i32_store(vm, 0, l469, 0u32, ops::i32_add(l469, 16i32))?;
                                            ops::i32_store(vm, 0, l469, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l469, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l469, 12u32, 1i32)?;
                                            l470 = l469;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l471 = s_i32_0;
                                            ops::i32_store8(vm, 0, l471, 0u32, l468)?;
                                            ops::i32_store(vm, 0, l471, 4u32, l470)?;
                                            l472 = l471;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                            l473 = s_i32_0;
                                            ops::i32_store(vm, 0, l473, 0u32, l454)?;
                                            ops::i32_store8(vm, 0, l473, 4u32, l455)?;
                                            ops::i32_store(vm, 0, l473, 8u32, l456)?;
                                            ops::i32_store(vm, 0, l473, 12u32, l457)?;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l473, 16u32, l458)?;
                                            ops::i64_store(vm, 0, l473, 24u32, l459)?;
                                            ops::i32_store(vm, 0, l473, 32u32, l463)?;
                                            ops::i32_store(vm, 0, l473, 36u32, l467)?;
                                            ops::i32_store(vm, 0, l473, 40u32, l472)?;
                                            l474 = l473;
                                            l475 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l476 = s_i32_0;
                                            ops::i32_store(vm, 0, l476, 0u32, l474)?;
                                            ops::i64_store(vm, 0, l476, 8u32, l475)?;
                                            l477 = l476;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l452, 16u32)?;
                                            l478 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l479 = s_i32_0;
                                            ops::i32_store8(vm, 0, l479, 0u32, l453)?;
                                            ops::i32_store(vm, 0, l479, 4u32, l477)?;
                                            ops::i32_store8(vm, 0, l479, 8u32, l478)?;
                                            l480 = l479;
                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                            return Ok(l480);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l452, 8u32)?;
                                    l481 = s_i64_0;
                                    l482 = 0i64;
                                    l483 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l484 = s_i32_0;
                                    ops::i64_store(vm, 0, l484, 0u32, l482)?;
                                    ops::i64_store(vm, 0, l484, 8u32, l483)?;
                                    l485 = l484;
                                    l486 = 0i64;
                                    l487 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l488 = s_i32_0;
                                    ops::i64_store(vm, 0, l488, 0u32, l486)?;
                                    ops::i64_store(vm, 0, l488, 8u32, l487)?;
                                    l489 = l488;
                                    l490 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l491 = s_i32_0;
                                    ops::i32_store(vm, 0, l491, 0u32, ops::i32_add(l491, 16i32))?;
                                    ops::i32_store(vm, 0, l491, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l491, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l491, 12u32, 1i32)?;
                                    l492 = l491;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l493 = s_i32_0;
                                    ops::i32_store8(vm, 0, l493, 0u32, l490)?;
                                    ops::i32_store(vm, 0, l493, 4u32, l492)?;
                                    l494 = l493;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                    l495 = s_i32_0;
                                    ops::i32_store(vm, 0, l495, 0u32, l447)?;
                                    ops::i32_store8(vm, 0, l495, 4u32, l448)?;
                                    ops::i32_store(vm, 0, l495, 8u32, l449)?;
                                    ops::i32_store(vm, 0, l495, 12u32, l450)?;
                                    ops::i64_store(vm, 0, l495, 16u32, l451)?;
                                    ops::i64_store(vm, 0, l495, 24u32, l481)?;
                                    ops::i32_store(vm, 0, l495, 32u32, l485)?;
                                    ops::i32_store(vm, 0, l495, 36u32, l489)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l495, 40u32, l494)?;
                                    s_i32_0 = l495;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                    'blk_28: {
                                        if ops::i32_eq(l33, s_i32_1) != 0 {
                                            'blk_29: {
                                                if l62 != 0 {
                                                    l496 = 0i32;
                                                    l497 = 0i32;
                                                    l498 = 0i32;
                                                    l499 = 0i32;
                                                    l500 = 0i32;
                                                    l501 = 0i64;
                                                    l502 = 0i64;
                                                    l503 = 0i64;
                                                    l504 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l505 = s_i32_0;
                                                    ops::i64_store(vm, 0, l505, 0u32, l503)?;
                                                    ops::i64_store(vm, 0, l505, 8u32, l504)?;
                                                    l506 = l505;
                                                    l507 = 0i64;
                                                    l508 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l509 = s_i32_0;
                                                    ops::i64_store(vm, 0, l509, 0u32, l507)?;
                                                    ops::i64_store(vm, 0, l509, 8u32, l508)?;
                                                    l510 = l509;
                                                    l511 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l512 = s_i32_0;
                                                    ops::i32_store(vm, 0, l512, 0u32, ops::i32_add(l512, 16i32))?;
                                                    ops::i32_store(vm, 0, l512, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l512, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l512, 12u32, 1i32)?;
                                                    l513 = l512;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l514 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l514, 0u32, l511)?;
                                                    ops::i32_store(vm, 0, l514, 4u32, l513)?;
                                                    l515 = l514;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l516 = s_i32_0;
                                                    ops::i32_store(vm, 0, l516, 0u32, l497)?;
                                                    ops::i32_store8(vm, 0, l516, 4u32, l498)?;
                                                    ops::i32_store(vm, 0, l516, 8u32, l499)?;
                                                    ops::i32_store(vm, 0, l516, 12u32, l500)?;
                                                    ops::i64_store(vm, 0, l516, 16u32, l501)?;
                                                    ops::i64_store(vm, 0, l516, 24u32, l502)?;
                                                    ops::i32_store(vm, 0, l516, 32u32, l506)?;
                                                    ops::i32_store(vm, 0, l516, 36u32, l510)?;
                                                    ops::i32_store(vm, 0, l516, 40u32, l515)?;
                                                    l517 = l516;
                                                    l518 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l519 = s_i32_0;
                                                    ops::i32_store(vm, 0, l519, 0u32, l517)?;
                                                    ops::i64_store(vm, 0, l519, 8u32, l518)?;
                                                    l520 = l519;
                                                    l521 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l522 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l522, 0u32, l496)?;
                                                    ops::i32_store(vm, 0, l522, 4u32, l520)?;
                                                    ops::i32_store8(vm, 0, l522, 8u32, l521)?;
                                                    l523 = l522;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l523);
                                                } else {
                                                }
                                            }
                                            l524 = 6i32;
                                            l525 = 0i32;
                                            l526 = 0i32;
                                            l527 = 0i32;
                                            l528 = 0i64;
                                            l529 = 0i64;
                                            l530 = 0i64;
                                            l531 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l532 = s_i32_0;
                                            ops::i64_store(vm, 0, l532, 0u32, l530)?;
                                            ops::i64_store(vm, 0, l532, 8u32, l531)?;
                                            l533 = l532;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l248, host)?;
                                            l534 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l534, 0u32)?;
                                            'blk_30: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l535 = 0i32;
                                                    l536 = 0i32;
                                                    l537 = 0i32;
                                                    l538 = 0i32;
                                                    l539 = 0i32;
                                                    l540 = 0i64;
                                                    l541 = 0i64;
                                                    l542 = 0i64;
                                                    l543 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l544 = s_i32_0;
                                                    ops::i64_store(vm, 0, l544, 0u32, l542)?;
                                                    ops::i64_store(vm, 0, l544, 8u32, l543)?;
                                                    l545 = l544;
                                                    l546 = 0i64;
                                                    l547 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l548 = s_i32_0;
                                                    ops::i64_store(vm, 0, l548, 0u32, l546)?;
                                                    ops::i64_store(vm, 0, l548, 8u32, l547)?;
                                                    l549 = l548;
                                                    l550 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l551 = s_i32_0;
                                                    ops::i32_store(vm, 0, l551, 0u32, ops::i32_add(l551, 16i32))?;
                                                    ops::i32_store(vm, 0, l551, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l551, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l551, 12u32, 1i32)?;
                                                    l552 = l551;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l553 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store8(vm, 0, l553, 0u32, l550)?;
                                                    ops::i32_store(vm, 0, l553, 4u32, l552)?;
                                                    l554 = l553;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l555 = s_i32_0;
                                                    ops::i32_store(vm, 0, l555, 0u32, l536)?;
                                                    ops::i32_store8(vm, 0, l555, 4u32, l537)?;
                                                    ops::i32_store(vm, 0, l555, 8u32, l538)?;
                                                    ops::i32_store(vm, 0, l555, 12u32, l539)?;
                                                    ops::i64_store(vm, 0, l555, 16u32, l540)?;
                                                    ops::i64_store(vm, 0, l555, 24u32, l541)?;
                                                    ops::i32_store(vm, 0, l555, 32u32, l545)?;
                                                    ops::i32_store(vm, 0, l555, 36u32, l549)?;
                                                    ops::i32_store(vm, 0, l555, 40u32, l554)?;
                                                    l556 = l555;
                                                    l557 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l558 = s_i32_0;
                                                    ops::i32_store(vm, 0, l558, 0u32, l556)?;
                                                    ops::i64_store(vm, 0, l558, 8u32, l557)?;
                                                    l559 = l558;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l534, 8u32)?;
                                                    l560 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l561 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l561, 0u32, l535)?;
                                                    ops::i32_store(vm, 0, l561, 4u32, l559)?;
                                                    ops::i32_store8(vm, 0, l561, 8u32, l560)?;
                                                    l562 = l561;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l562);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l534, 4u32)?;
                                            l563 = s_i32_0;
                                            l564 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l565 = s_i32_0;
                                            ops::i32_store(vm, 0, l565, 0u32, ops::i32_add(l565, 16i32))?;
                                            ops::i32_store(vm, 0, l565, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l565, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l565, 12u32, 1i32)?;
                                            l566 = l565;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l567 = s_i32_0;
                                            ops::i32_store8(vm, 0, l567, 0u32, l564)?;
                                            ops::i32_store(vm, 0, l567, 4u32, l566)?;
                                            l568 = l567;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                            l569 = s_i32_0;
                                            ops::i32_store(vm, 0, l569, 0u32, l524)?;
                                            ops::i32_store8(vm, 0, l569, 4u32, l525)?;
                                            ops::i32_store(vm, 0, l569, 8u32, l526)?;
                                            ops::i32_store(vm, 0, l569, 12u32, l527)?;
                                            ops::i64_store(vm, 0, l569, 16u32, l528)?;
                                            ops::i64_store(vm, 0, l569, 24u32, l529)?;
                                            ops::i32_store(vm, 0, l569, 32u32, l533)?;
                                            ops::i32_store(vm, 0, l569, 36u32, l563)?;
                                            ops::i32_store(vm, 0, l569, 40u32, l568)?;
                                            s_i32_0 = l569;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                            'blk_31: {
                                                if ops::i32_eq(l33, s_i32_1) != 0 {
                                                    l570 = 1i32;
                                                    l571 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l248, host)?;
                                                    l572 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l572, 0u32)?;
                                                    'blk_32: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l573 = 0i32;
                                                            l574 = 0i32;
                                                            l575 = 0i32;
                                                            l576 = 0i32;
                                                            l577 = 0i32;
                                                            l578 = 0i64;
                                                            l579 = 0i64;
                                                            l580 = 0i64;
                                                            l581 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l582 = s_i32_0;
                                                            ops::i64_store(vm, 0, l582, 0u32, l580)?;
                                                            ops::i64_store(vm, 0, l582, 8u32, l581)?;
                                                            l583 = l582;
                                                            l584 = 0i64;
                                                            l585 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l586 = s_i32_0;
                                                            ops::i64_store(vm, 0, l586, 0u32, l584)?;
                                                            ops::i64_store(vm, 0, l586, 8u32, l585)?;
                                                            l587 = l586;
                                                            l588 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l589 = s_i32_0;
                                                            ops::i32_store(vm, 0, l589, 0u32, ops::i32_add(l589, 16i32))?;
                                                            ops::i32_store(vm, 0, l589, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l589, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l589, 12u32, 1i32)?;
                                                            l590 = l589;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l591 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l591, 0u32, l588)?;
                                                            ops::i32_store(vm, 0, l591, 4u32, l590)?;
                                                            l592 = l591;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                            l593 = s_i32_0;
                                                            ops::i32_store(vm, 0, l593, 0u32, l574)?;
                                                            ops::i32_store8(vm, 0, l593, 4u32, l575)?;
                                                            ops::i32_store(vm, 0, l593, 8u32, l576)?;
                                                            ops::i32_store(vm, 0, l593, 12u32, l577)?;
                                                            ops::i64_store(vm, 0, l593, 16u32, l578)?;
                                                            ops::i64_store(vm, 0, l593, 24u32, l579)?;
                                                            ops::i32_store(vm, 0, l593, 32u32, l583)?;
                                                            ops::i32_store(vm, 0, l593, 36u32, l587)?;
                                                            ops::i32_store(vm, 0, l593, 40u32, l592)?;
                                                            l594 = l593;
                                                            l595 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l596 = s_i32_0;
                                                            ops::i32_store(vm, 0, l596, 0u32, l594)?;
                                                            ops::i64_store(vm, 0, l596, 8u32, l595)?;
                                                            l597 = l596;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l572, 8u32)?;
                                                            l598 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l599 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l599, 0u32, l573)?;
                                                            ops::i32_store(vm, 0, l599, 4u32, l597)?;
                                                            ops::i32_store8(vm, 0, l599, 8u32, l598)?;
                                                            l600 = l599;
                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                            return Ok(l600);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l572, 4u32)?;
                                                    l601 = s_i32_0;
                                                    l602 = 0i32;
                                                    l603 = 0i64;
                                                    l604 = 0i64;
                                                    l605 = 0i64;
                                                    l606 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l607 = s_i32_0;
                                                    ops::i64_store(vm, 0, l607, 0u32, l605)?;
                                                    ops::i64_store(vm, 0, l607, 8u32, l606)?;
                                                    l608 = l607;
                                                    l609 = 0i64;
                                                    l610 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l611 = s_i32_0;
                                                    ops::i64_store(vm, 0, l611, 0u32, l609)?;
                                                    ops::i64_store(vm, 0, l611, 8u32, l610)?;
                                                    l612 = l611;
                                                    l613 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l614 = s_i32_0;
                                                    ops::i32_store(vm, 0, l614, 0u32, ops::i32_add(l614, 16i32))?;
                                                    ops::i32_store(vm, 0, l614, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l614, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l614, 12u32, 1i32)?;
                                                    l615 = l614;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l616 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l616, 0u32, l613)?;
                                                    ops::i32_store(vm, 0, l616, 4u32, l615)?;
                                                    l617 = l616;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l618 = s_i32_0;
                                                    ops::i32_store(vm, 0, l618, 0u32, l570)?;
                                                    ops::i32_store8(vm, 0, l618, 4u32, l571)?;
                                                    ops::i32_store(vm, 0, l618, 8u32, l601)?;
                                                    ops::i32_store(vm, 0, l618, 12u32, l602)?;
                                                    ops::i64_store(vm, 0, l618, 16u32, l603)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i64_store(vm, 0, l618, 24u32, l604)?;
                                                    ops::i32_store(vm, 0, l618, 32u32, l608)?;
                                                    ops::i32_store(vm, 0, l618, 36u32, l612)?;
                                                    ops::i32_store(vm, 0, l618, 40u32, l617)?;
                                                    s_i32_0 = l618;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                                    'blk_33: {
                                                        if ops::i32_eq(l33, s_i32_1) != 0 {
                                                            l619 = 3i32;
                                                            l620 = 0i32;
                                                            l621 = 0i32;
                                                            l622 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l248, host)?;
                                                            l623 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l623, 0u32)?;
                                                            'blk_34: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l624 = 0i32;
                                                                    l625 = 0i32;
                                                                    l626 = 0i32;
                                                                    l627 = 0i32;
                                                                    l628 = 0i32;
                                                                    l629 = 0i64;
                                                                    l630 = 0i64;
                                                                    l631 = 0i64;
                                                                    l632 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l633 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l633, 0u32, l631)?;
                                                                    ops::i64_store(vm, 0, l633, 8u32, l632)?;
                                                                    l634 = l633;
                                                                    l635 = 0i64;
                                                                    l636 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l637 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l637, 0u32, l635)?;
                                                                    ops::i64_store(vm, 0, l637, 8u32, l636)?;
                                                                    l638 = l637;
                                                                    l639 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l640 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l640, 0u32, ops::i32_add(l640, 16i32))?;
                                                                    ops::i32_store(vm, 0, l640, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l640, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l640, 12u32, 1i32)?;
                                                                    l641 = l640;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                    l642 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l642, 0u32, l639)?;
                                                                    ops::i32_store(vm, 0, l642, 4u32, l641)?;
                                                                    l643 = l642;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                                    l644 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l644, 0u32, l625)?;
                                                                    ops::i32_store8(vm, 0, l644, 4u32, l626)?;
                                                                    ops::i32_store(vm, 0, l644, 8u32, l627)?;
                                                                    ops::i32_store(vm, 0, l644, 12u32, l628)?;
                                                                    ops::i64_store(vm, 0, l644, 16u32, l629)?;
                                                                    ops::i64_store(vm, 0, l644, 24u32, l630)?;
                                                                    ops::i32_store(vm, 0, l644, 32u32, l634)?;
                                                                    ops::i32_store(vm, 0, l644, 36u32, l638)?;
                                                                    ops::i32_store(vm, 0, l644, 40u32, l643)?;
                                                                    l645 = l644;
                                                                    l646 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l647 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l647, 0u32, l645)?;
                                                                    ops::i64_store(vm, 0, l647, 8u32, l646)?;
                                                                    l648 = l647;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l623, 16u32)?;
                                                                    l649 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                    l650 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l650, 0u32, l624)?;
                                                                    ops::i32_store(vm, 0, l650, 4u32, l648)?;
                                                                    ops::i32_store8(vm, 0, l650, 8u32, l649)?;
                                                                    l651 = l650;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l651);
                                                                } else {
                                                                }
                                                            }
                                                            s_i64_0 = ops::i64_load(vm, 0, l623, 8u32)?;
                                                            l652 = s_i64_0;
                                                            l653 = 0i64;
                                                            l654 = 0i64;
                                                            l655 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l656 = s_i32_0;
                                                            ops::i64_store(vm, 0, l656, 0u32, l654)?;
                                                            ops::i64_store(vm, 0, l656, 8u32, l655)?;
                                                            l657 = l656;
                                                            l658 = 0i64;
                                                            l659 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l660 = s_i32_0;
                                                            ops::i64_store(vm, 0, l660, 0u32, l658)?;
                                                            ops::i64_store(vm, 0, l660, 8u32, l659)?;
                                                            l661 = l660;
                                                            l662 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l663 = s_i32_0;
                                                            ops::i32_store(vm, 0, l663, 0u32, ops::i32_add(l663, 16i32))?;
                                                            ops::i32_store(vm, 0, l663, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l663, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l663, 12u32, 1i32)?;
                                                            l664 = l663;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l665 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l665, 0u32, l662)?;
                                                            ops::i32_store(vm, 0, l665, 4u32, l664)?;
                                                            l666 = l665;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                            l667 = s_i32_0;
                                                            ops::i32_store(vm, 0, l667, 0u32, l619)?;
                                                            ops::i32_store8(vm, 0, l667, 4u32, l620)?;
                                                            ops::i32_store(vm, 0, l667, 8u32, l621)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l667, 12u32, l622)?;
                                                            ops::i64_store(vm, 0, l667, 16u32, l652)?;
                                                            ops::i64_store(vm, 0, l667, 24u32, l653)?;
                                                            ops::i32_store(vm, 0, l667, 32u32, l657)?;
                                                            ops::i32_store(vm, 0, l667, 36u32, l661)?;
                                                            ops::i32_store(vm, 0, l667, 40u32, l666)?;
                                                            s_i32_0 = l667;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                                            'blk_35: {
                                                                if ops::i32_eq(l33, s_i32_1) != 0 {
                                                                    l668 = 5i32;
                                                                    l669 = 0i32;
                                                                    l670 = 0i32;
                                                                    l671 = 0i32;
                                                                    l672 = 0i64;
                                                                    l673 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l248, host)?;
                                                                    l674 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l674, 0u32)?;
                                                                    'blk_36: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            l675 = 0i32;
                                                                            l676 = 0i32;
                                                                            l677 = 0i32;
                                                                            l678 = 0i32;
                                                                            l679 = 0i32;
                                                                            l680 = 0i64;
                                                                            l681 = 0i64;
                                                                            l682 = 0i64;
                                                                            l683 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l684 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l684, 0u32, l682)?;
                                                                            ops::i64_store(vm, 0, l684, 8u32, l683)?;
                                                                            l685 = l684;
                                                                            l686 = 0i64;
                                                                            l687 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l688 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l688, 0u32, l686)?;
                                                                            ops::i64_store(vm, 0, l688, 8u32, l687)?;
                                                                            l689 = l688;
                                                                            l690 = 0i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l691 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l691, 0u32, ops::i32_add(l691, 16i32))?;
                                                                            ops::i32_store(vm, 0, l691, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l691, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l691, 12u32, 1i32)?;
                                                                            l692 = l691;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                            l693 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l693, 0u32, l690)?;
                                                                            ops::i32_store(vm, 0, l693, 4u32, l692)?;
                                                                            l694 = l693;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                                            l695 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l695, 0u32, l676)?;
                                                                            ops::i32_store8(vm, 0, l695, 4u32, l677)?;
                                                                            ops::i32_store(vm, 0, l695, 8u32, l678)?;
                                                                            ops::i32_store(vm, 0, l695, 12u32, l679)?;
                                                                            ops::i64_store(vm, 0, l695, 16u32, l680)?;
                                                                            ops::i64_store(vm, 0, l695, 24u32, l681)?;
                                                                            ops::i32_store(vm, 0, l695, 32u32, l685)?;
                                                                            ops::i32_store(vm, 0, l695, 36u32, l689)?;
                                                                            ops::i32_store(vm, 0, l695, 40u32, l694)?;
                                                                            l696 = l695;
                                                                            l697 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l698 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l698, 0u32, l696)?;
                                                                            ops::i64_store(vm, 0, l698, 8u32, l697)?;
                                                                            l699 = l698;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l674, 8u32)?;
                                                                            l700 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                            l701 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l701, 0u32, l675)?;
                                                                            ops::i32_store(vm, 0, l701, 4u32, l699)?;
                                                                            ops::i32_store8(vm, 0, l701, 8u32, l700)?;
                                                                            l702 = l701;
                                                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                            return Ok(l702);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_0 = ops::i32_load(vm, 0, l674, 4u32)?;
                                                                    l703 = s_i32_0;
                                                                    l704 = 0i64;
                                                                    l705 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l706 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l706, 0u32, l704)?;
                                                                    ops::i64_store(vm, 0, l706, 8u32, l705)?;
                                                                    l707 = l706;
                                                                    l708 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l709 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l709, 0u32, ops::i32_add(l709, 16i32))?;
                                                                    ops::i32_store(vm, 0, l709, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l709, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l709, 12u32, 1i32)?;
                                                                    l710 = l709;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                    l711 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l711, 0u32, l708)?;
                                                                    ops::i32_store(vm, 0, l711, 4u32, l710)?;
                                                                    l712 = l711;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                                    l713 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l713, 0u32, l668)?;
                                                                    ops::i32_store8(vm, 0, l713, 4u32, l669)?;
                                                                    ops::i32_store(vm, 0, l713, 8u32, l670)?;
                                                                    ops::i32_store(vm, 0, l713, 12u32, l671)?;
                                                                    ops::i64_store(vm, 0, l713, 16u32, l672)?;
                                                                    ops::i64_store(vm, 0, l713, 24u32, l673)?;
                                                                    vm.deduct_1(host)?;
                                                                    ops::i32_store(vm, 0, l713, 32u32, l703)?;
                                                                    ops::i32_store(vm, 0, l713, 36u32, l707)?;
                                                                    ops::i32_store(vm, 0, l713, 40u32, l712)?;
                                                                    s_i32_0 = l713;
                                                                } else {
                                                                    l714 = 0i32;
                                                                    l715 = 0i32;
                                                                    l716 = 0i32;
                                                                    l717 = 0i32;
                                                                    l718 = 0i32;
                                                                    l719 = 0i64;
                                                                    l720 = 0i64;
                                                                    l721 = 0i64;
                                                                    l722 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l723 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l723, 0u32, l721)?;
                                                                    ops::i64_store(vm, 0, l723, 8u32, l722)?;
                                                                    l724 = l723;
                                                                    l725 = 0i64;
                                                                    l726 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l727 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l727, 0u32, l725)?;
                                                                    ops::i64_store(vm, 0, l727, 8u32, l726)?;
                                                                    l728 = l727;
                                                                    l729 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l730 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l730, 0u32, ops::i32_add(l730, 16i32))?;
                                                                    ops::i32_store(vm, 0, l730, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l730, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l730, 12u32, 1i32)?;
                                                                    l731 = l730;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                    l732 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l732, 0u32, l729)?;
                                                                    ops::i32_store(vm, 0, l732, 4u32, l731)?;
                                                                    l733 = l732;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                                    l734 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l734, 0u32, l715)?;
                                                                    ops::i32_store8(vm, 0, l734, 4u32, l716)?;
                                                                    ops::i32_store(vm, 0, l734, 8u32, l717)?;
                                                                    ops::i32_store(vm, 0, l734, 12u32, l718)?;
                                                                    ops::i64_store(vm, 0, l734, 16u32, l719)?;
                                                                    ops::i64_store(vm, 0, l734, 24u32, l720)?;
                                                                    ops::i32_store(vm, 0, l734, 32u32, l724)?;
                                                                    ops::i32_store(vm, 0, l734, 36u32, l728)?;
                                                                    ops::i32_store(vm, 0, l734, 40u32, l733)?;
                                                                    l735 = l734;
                                                                    l736 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l737 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l737, 0u32, l735)?;
                                                                    ops::i64_store(vm, 0, l737, 8u32, l736)?;
                                                                    l738 = l737;
                                                                    l739 = 6i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                    l740 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l740, 0u32, l714)?;
                                                                    ops::i32_store(vm, 0, l740, 4u32, l738)?;
                                                                    ops::i32_store8(vm, 0, l740, 8u32, l739)?;
                                                                    l741 = l740;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l741);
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
    l742 = s_i32_0;
    vm.deduct_1(host)?;
    l743 = 1i32;
    l744 = l742;
    l745 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l746 = s_i32_0;
    ops::i32_store(vm, 0, l746, 0u32, l744)?;
    ops::i64_store(vm, 0, l746, 8u32, l745)?;
    l747 = l746;
    l748 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l749 = s_i32_0;
    ops::i32_store8(vm, 0, l749, 0u32, l743)?;
    ops::i32_store(vm, 0, l749, 4u32, l747)?;
    ops::i32_store8(vm, 0, l749, 8u32, l748)?;
    l750 = l749;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l750);
    }

    #[inline(never)]
    pub fn f_637b406d1369(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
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
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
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
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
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
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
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
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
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
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i64 = 0i64;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i64 = 0i64;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i64 = 0i64;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i64 = 0i64;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i64 = 0i64;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
    l3 = s_i64_0;
    l15 = 0i32;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l14 = l17;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 8u32)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l19)?;
                    ops::i32_store(vm, 0, l26, 4u32, l24)?;
                    ops::i32_store8(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l28 = s_i32_0;
            l29 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l28, 0u32)?;
            l30 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l14 = l31;
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            l3 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    l34 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_lt_u(l3, l33) != 0 {
                    s_i32_0 = ops::i32_eqz(l34);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l34 = 1i32;
                } else {
                    l35 = l0;
                    l36 = l3;
                    s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l37 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                            s_i32_0 = l39;
                        } else {
                            l40 = 0i32;
                            l41 = 0i64;
                            l42 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            l44 = l43;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store8(vm, 0, l45, 0u32, l40)?;
                            ops::i32_store(vm, 0, l45, 4u32, l44)?;
                            s_i32_0 = l45;
                        }
                    }
                    l46 = s_i32_0;
                    l47 = 6i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l48 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                            l49 = s_i32_0;
                            l50 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                            ops::i32_store(vm, 0, l51, 4u32, l49)?;
                            ops::i32_store8(vm, 0, l51, 8u32, l50)?;
                            s_i32_0 = l51;
                        } else {
                            l52 = 0i32;
                            l53 = 0i64;
                            l54 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l55 = s_i32_0;
                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                            l56 = l55;
                            l57 = l47;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store8(vm, 0, l58, 0u32, l52)?;
                            ops::i32_store(vm, 0, l58, 4u32, l56)?;
                            ops::i32_store8(vm, 0, l58, 8u32, l57)?;
                            s_i32_0 = l58;
                        }
                    }
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l60 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            l62 = l61;
                            l63 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, l62)?;
                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                            l65 = l64;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 8u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store8(vm, 0, l67, 0u32, l60)?;
                            ops::i32_store(vm, 0, l67, 4u32, l65)?;
                            ops::i32_store8(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l68);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l69 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l69, host)?;
                    l70 = s_i32_1;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                    s_i32_0 = l32;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_1) != 0 {
                            l71 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l72 = s_i32_1;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            l73 = l72;
                            l74 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l75 = s_i32_1;
                            ops::i32_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l70, 2u32)?;
                            l77 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l78 = s_i32_1;
                            ops::i32_store8(vm, 0, l78, 0u32, l71)?;
                            ops::i32_store(vm, 0, l78, 4u32, l76)?;
                            ops::i32_store8(vm, 0, l78, 8u32, l77)?;
                            l79 = l78;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l79);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load8_u(vm, 0, l70, 1u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
                    l3 = ops::i64_add(l3, 1i64);
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_12: {
        if ops::i32_eqz(l34) != 0 {
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            l83 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            l86 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l87 = s_i32_0;
            ops::i32_store8(vm, 0, l87, 0u32, l80)?;
            ops::i32_store(vm, 0, l87, 4u32, l85)?;
            ops::i32_store8(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l88);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l32, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
    l90 = ops::i64_extend_i32_u(s_i32_0);
    l91 = l90;
    l92 = 4i64;
    vm.deduct_1(host)?;
    'blk_13: {
        if ops::i64_eq(l92, 0i64) != 0 {
            l93 = 0i32;
            l94 = 0i64;
            l95 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l93)?;
            ops::i64_store(vm, 0, l96, 8u32, l94)?;
            ops::i32_store8(vm, 0, l96, 16u32, l95)?;
            s_i32_0 = l96;
        } else {
            l97 = 1i32;
            s_i64_0 = ops::i64_rem_u(l91, l92)?;
            l98 = s_i64_0;
            l99 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l100 = s_i32_0;
            ops::i32_store8(vm, 0, l100, 0u32, l97)?;
            ops::i64_store(vm, 0, l100, 8u32, l98)?;
            ops::i32_store8(vm, 0, l100, 16u32, l99)?;
            s_i32_0 = l100;
        }
    }
    l101 = s_i32_0;
    l102 = 1i64;
    s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l101, 8u32)?;
        } else {
            s_i64_0 = l102;
        }
    }
    'blk_15: {
        if ops::i64_ne(s_i64_0, 0i64) != 0 {
            l103 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            l106 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            l109 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l110 = s_i32_0;
            ops::i32_store8(vm, 0, l110, 0u32, l103)?;
            ops::i32_store(vm, 0, l110, 4u32, l108)?;
            ops::i32_store8(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l111);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l90, host)?;
    l112 = s_i32_0;
    l113 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l113, l90)) != 0 {
                break 'blk_16;
            }
            l114 = l89;
            l115 = l113;
            s_i32_1 = ops::i32_load(vm, 0, l114, 4u32)?;
            'blk_18: {
                if ops::i64_lt_u(l115, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l116 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l114, l115, host)?;
                    l117 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store8(vm, 0, l118, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l118, 1u32, l117)?;
                    s_i32_0 = l118;
                } else {
                    l119 = 0i32;
                    l120 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store8(vm, 0, l121, 0u32, l119)?;
                    ops::i32_store8(vm, 0, l121, 1u32, l120)?;
                    s_i32_0 = l121;
                }
            }
            l122 = s_i32_0;
            l123 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l124 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 1u32)?;
                    l125 = s_i32_0;
                    l126 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store8(vm, 0, l127, 0u32, l124)?;
                    ops::i32_store8(vm, 0, l127, 1u32, l125)?;
                    ops::i32_store8(vm, 0, l127, 2u32, l126)?;
                    s_i32_0 = l127;
                } else {
                    l128 = 0i32;
                    l129 = 0i32;
                    l130 = l123;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l128)?;
                    ops::i32_store8(vm, 0, l131, 1u32, l129)?;
                    ops::i32_store8(vm, 0, l131, 2u32, l130)?;
                    s_i32_0 = l131;
                }
            }
            l132 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
            'blk_20: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l133 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l134 = s_i32_0;
                    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                    ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                    l135 = l134;
                    l136 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l137 = s_i32_0;
                    ops::i32_store(vm, 0, l137, 0u32, l135)?;
                    ops::i64_store(vm, 0, l137, 8u32, l136)?;
                    l138 = l137;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 2u32)?;
                    l139 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l140 = s_i32_0;
                    ops::i32_store8(vm, 0, l140, 0u32, l133)?;
                    ops::i32_store(vm, 0, l140, 4u32, l138)?;
                    ops::i32_store8(vm, 0, l140, 8u32, l139)?;
                    l141 = l140;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l141);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l132, 1u32)?;
            l142 = s_i32_0;
            l143 = l89;
            l144 = ops::i64_add(l113, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l143, 4u32)?;
            'blk_21: {
                if ops::i64_lt_u(l144, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l145 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l143, l144, host)?;
                    l146 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                    ops::i32_store8(vm, 0, l147, 1u32, l146)?;
                    s_i32_0 = l147;
                } else {
                    l148 = 0i32;
                    l149 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store8(vm, 0, l150, 0u32, l148)?;
                    ops::i32_store8(vm, 0, l150, 1u32, l149)?;
                    s_i32_0 = l150;
                }
            }
            l151 = s_i32_0;
            l152 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l151, 0u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    l153 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l151, 1u32)?;
                    l154 = s_i32_0;
                    l155 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l156 = s_i32_0;
                    ops::i32_store8(vm, 0, l156, 0u32, l153)?;
                    ops::i32_store8(vm, 0, l156, 1u32, l154)?;
                    ops::i32_store8(vm, 0, l156, 2u32, l155)?;
                    s_i32_0 = l156;
                } else {
                    l157 = 0i32;
                    l158 = 0i32;
                    l159 = l152;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store8(vm, 0, l160, 0u32, l157)?;
                    ops::i32_store8(vm, 0, l160, 1u32, l158)?;
                    ops::i32_store8(vm, 0, l160, 2u32, l159)?;
                    s_i32_0 = l160;
                }
            }
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            'blk_23: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l162 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    l164 = l163;
                    l165 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store(vm, 0, l166, 0u32, l164)?;
                    ops::i64_store(vm, 0, l166, 8u32, l165)?;
                    l167 = l166;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l161, 2u32)?;
                    l168 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store8(vm, 0, l169, 0u32, l162)?;
                    ops::i32_store(vm, 0, l169, 4u32, l167)?;
                    ops::i32_store8(vm, 0, l169, 8u32, l168)?;
                    l170 = l169;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l170);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 1u32)?;
            l171 = s_i32_0;
            l172 = l89;
            l173 = ops::i64_add(l113, 2i64);
            s_i32_1 = ops::i32_load(vm, 0, l172, 4u32)?;
            'blk_24: {
                if ops::i64_lt_u(l173, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l174 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l172, l173, host)?;
                    l175 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store8(vm, 0, l176, 0u32, l174)?;
                    ops::i32_store8(vm, 0, l176, 1u32, l175)?;
                    s_i32_0 = l176;
                } else {
                    l177 = 0i32;
                    l178 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l179 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l179, 0u32, l177)?;
                    ops::i32_store8(vm, 0, l179, 1u32, l178)?;
                    s_i32_0 = l179;
                }
            }
            l180 = s_i32_0;
            l181 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l180, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l182 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l180, 1u32)?;
                    l183 = s_i32_0;
                    l184 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l185 = s_i32_0;
                    ops::i32_store8(vm, 0, l185, 0u32, l182)?;
                    ops::i32_store8(vm, 0, l185, 1u32, l183)?;
                    ops::i32_store8(vm, 0, l185, 2u32, l184)?;
                    s_i32_0 = l185;
                } else {
                    l186 = 0i32;
                    l187 = 0i32;
                    l188 = l181;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l189 = s_i32_0;
                    ops::i32_store8(vm, 0, l189, 0u32, l186)?;
                    ops::i32_store8(vm, 0, l189, 1u32, l187)?;
                    ops::i32_store8(vm, 0, l189, 2u32, l188)?;
                    s_i32_0 = l189;
                }
            }
            l190 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
            'blk_26: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l191 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l192 = s_i32_0;
                    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                    l193 = l192;
                    l194 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l195 = s_i32_0;
                    ops::i32_store(vm, 0, l195, 0u32, l193)?;
                    ops::i64_store(vm, 0, l195, 8u32, l194)?;
                    l196 = l195;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 2u32)?;
                    l197 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l198 = s_i32_0;
                    ops::i32_store8(vm, 0, l198, 0u32, l191)?;
                    ops::i32_store(vm, 0, l198, 4u32, l196)?;
                    ops::i32_store8(vm, 0, l198, 8u32, l197)?;
                    l199 = l198;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l199);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l190, 1u32)?;
            l200 = s_i32_0;
            l201 = l89;
            l202 = ops::i64_add(l113, 3i64);
            s_i32_1 = ops::i32_load(vm, 0, l201, 4u32)?;
            'blk_27: {
                if ops::i64_lt_u(l202, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l203 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l201, l202, host)?;
                    l204 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l205 = s_i32_0;
                    ops::i32_store8(vm, 0, l205, 0u32, l203)?;
                    ops::i32_store8(vm, 0, l205, 1u32, l204)?;
                    s_i32_0 = l205;
                } else {
                    l206 = 0i32;
                    l207 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l208 = s_i32_0;
                    ops::i32_store8(vm, 0, l208, 0u32, l206)?;
                    ops::i32_store8(vm, 0, l208, 1u32, l207)?;
                    s_i32_0 = l208;
                }
            }
            l209 = s_i32_0;
            l210 = 6i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l209, 0u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l211 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l209, 1u32)?;
                    l212 = s_i32_0;
                    l213 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l214 = s_i32_0;
                    ops::i32_store8(vm, 0, l214, 0u32, l211)?;
                    ops::i32_store8(vm, 0, l214, 1u32, l212)?;
                    ops::i32_store8(vm, 0, l214, 2u32, l213)?;
                    s_i32_0 = l214;
                } else {
                    l215 = 0i32;
                    l216 = 0i32;
                    l217 = l210;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l218 = s_i32_0;
                    ops::i32_store8(vm, 0, l218, 0u32, l215)?;
                    ops::i32_store8(vm, 0, l218, 1u32, l216)?;
                    ops::i32_store8(vm, 0, l218, 2u32, l217)?;
                    s_i32_0 = l218;
                }
            }
            l219 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l219, 0u32)?;
            'blk_29: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l220 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l221 = s_i32_0;
                    ops::i32_store(vm, 0, l221, 0u32, ops::i32_add(l221, 16i32))?;
                    ops::i32_store(vm, 0, l221, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l221, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l221, 12u32, 1i32)?;
                    l222 = l221;
                    l223 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l224 = s_i32_0;
                    ops::i32_store(vm, 0, l224, 0u32, l222)?;
                    ops::i64_store(vm, 0, l224, 8u32, l223)?;
                    l225 = l224;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l219, 2u32)?;
                    l226 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l227 = s_i32_0;
                    ops::i32_store8(vm, 0, l227, 0u32, l220)?;
                    ops::i32_store(vm, 0, l227, 4u32, l225)?;
                    ops::i32_store8(vm, 0, l227, 8u32, l226)?;
                    l228 = l227;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l228);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l219, 1u32)?;
            l229 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l142, 64i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l171, 64i32, host)?;
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l230 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l231 = s_i32_0;
                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                    l232 = l231;
                    l233 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l234 = s_i32_0;
                    ops::i32_store(vm, 0, l234, 0u32, l232)?;
                    ops::i64_store(vm, 0, l234, 8u32, l233)?;
                    vm.deduct_1(host)?;
                    l235 = l234;
                    l236 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l237 = s_i32_0;
                    ops::i32_store8(vm, 0, l237, 0u32, l230)?;
                    ops::i32_store(vm, 0, l237, 4u32, l235)?;
                    ops::i32_store8(vm, 0, l237, 8u32, l236)?;
                    l238 = l237;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l238);
                } else {
                }
            }
            l239 = l142;
            l240 = 2i32;
            'blk_32: {
                if ops::i32_ge_u(l240, 8i32) != 0 {
                    l241 = 0i32;
                    l242 = 0i32;
                    l243 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store8(vm, 0, l244, 0u32, l241)?;
                    ops::i32_store8(vm, 0, l244, 1u32, l242)?;
                    ops::i32_store8(vm, 0, l244, 2u32, l243)?;
                    s_i32_0 = l244;
                } else {
                    l245 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l239, l240, host)?;
                    l246 = s_i32_0;
                    l247 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l248 = s_i32_0;
                    ops::i32_store8(vm, 0, l248, 0u32, l245)?;
                    ops::i32_store8(vm, 0, l248, 1u32, l246)?;
                    ops::i32_store8(vm, 0, l248, 2u32, l247)?;
                    s_i32_0 = l248;
                }
            }
            l249 = s_i32_0;
            l250 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l249, 0u32)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l249, 1u32)?;
                } else {
                    s_i32_0 = l250;
                }
            }
            l251 = s_i32_0;
            l252 = l171;
            l253 = 4i32;
            'blk_34: {
                if ops::i32_ge_u(l253, 8i32) != 0 {
                    l254 = 0i32;
                    l255 = 0i32;
                    l256 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l257 = s_i32_0;
                    ops::i32_store8(vm, 0, l257, 0u32, l254)?;
                    ops::i32_store8(vm, 0, l257, 1u32, l255)?;
                    ops::i32_store8(vm, 0, l257, 2u32, l256)?;
                    s_i32_0 = l257;
                } else {
                    l258 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l252, l253, host)?;
                    l259 = s_i32_0;
                    l260 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l261 = s_i32_0;
                    ops::i32_store8(vm, 0, l261, 0u32, l258)?;
                    ops::i32_store8(vm, 0, l261, 1u32, l259)?;
                    ops::i32_store8(vm, 0, l261, 2u32, l260)?;
                    s_i32_0 = l261;
                }
            }
            l262 = s_i32_0;
            l263 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l262, 0u32)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l262, 1u32)?;
                } else {
                    s_i32_0 = l263;
                }
            }
            l264 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l112, ops::i32_and(ops::i32_or(l251, l264), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l200, 64i32, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    l265 = ops::i32_and(ops::i32_and(l171, 15i32), 255i32);
                    l266 = 4i32;
                    'blk_37: {
                        if ops::i32_ge_u(l266, 8i32) != 0 {
                            l267 = 0i32;
                            l268 = 0i32;
                            l269 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l270 = s_i32_0;
                            ops::i32_store8(vm, 0, l270, 0u32, l267)?;
                            ops::i32_store8(vm, 0, l270, 1u32, l268)?;
                            ops::i32_store8(vm, 0, l270, 2u32, l269)?;
                            s_i32_0 = l270;
                        } else {
                            l271 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l265, l266, host)?;
                            l272 = s_i32_0;
                            l273 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l274 = s_i32_0;
                            ops::i32_store8(vm, 0, l274, 0u32, l271)?;
                            ops::i32_store8(vm, 0, l274, 1u32, l272)?;
                            ops::i32_store8(vm, 0, l274, 2u32, l273)?;
                            s_i32_0 = l274;
                        }
                    }
                    l275 = s_i32_0;
                    l276 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l275, 0u32)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l275, 1u32)?;
                        } else {
                            s_i32_0 = l276;
                        }
                    }
                    l277 = s_i32_0;
                    l278 = l200;
                    l279 = 2i32;
                    'blk_39: {
                        if ops::i32_ge_u(l279, 8i32) != 0 {
                            l280 = 0i32;
                            l281 = 0i32;
                            l282 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l283 = s_i32_0;
                            ops::i32_store8(vm, 0, l283, 0u32, l280)?;
                            ops::i32_store8(vm, 0, l283, 1u32, l281)?;
                            ops::i32_store8(vm, 0, l283, 2u32, l282)?;
                            s_i32_0 = l283;
                        } else {
                            l284 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l278, l279, host)?;
                            l285 = s_i32_0;
                            l286 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l287 = s_i32_0;
                            ops::i32_store8(vm, 0, l287, 0u32, l284)?;
                            ops::i32_store8(vm, 0, l287, 1u32, l285)?;
                            ops::i32_store8(vm, 0, l287, 2u32, l286)?;
                            s_i32_0 = l287;
                        }
                    }
                    l288 = s_i32_0;
                    l289 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l288, 0u32)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l288, 1u32)?;
                        } else {
                            s_i32_0 = l289;
                        }
                    }
                    l290 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l112, ops::i32_and(ops::i32_or(l277, l290), 255i32), host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l229, 64i32, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l291 = ops::i32_and(ops::i32_and(l200, 3i32), 255i32);
                            l292 = 6i32;
                            'blk_42: {
                                if ops::i32_ge_u(l292, 8i32) != 0 {
                                    l293 = 0i32;
                                    l294 = 0i32;
                                    l295 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l296 = s_i32_0;
                                    ops::i32_store8(vm, 0, l296, 0u32, l293)?;
                                    ops::i32_store8(vm, 0, l296, 1u32, l294)?;
                                    ops::i32_store8(vm, 0, l296, 2u32, l295)?;
                                    s_i32_0 = l296;
                                } else {
                                    l297 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l291, l292, host)?;
                                    l298 = s_i32_0;
                                    l299 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l300 = s_i32_0;
                                    ops::i32_store8(vm, 0, l300, 0u32, l297)?;
                                    ops::i32_store8(vm, 0, l300, 1u32, l298)?;
                                    ops::i32_store8(vm, 0, l300, 2u32, l299)?;
                                    s_i32_0 = l300;
                                }
                            }
                            l301 = s_i32_0;
                            l302 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l301, 0u32)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l301, 1u32)?;
                                } else {
                                    s_i32_0 = l302;
                                }
                            }
                            l303 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l112, ops::i32_and(ops::i32_or(l303, l229), 255i32), host)?;
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l229, 64i32, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l304 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l305 = s_i32_0;
                            ops::i32_store(vm, 0, l305, 0u32, ops::i32_add(l305, 16i32))?;
                            ops::i32_store(vm, 0, l305, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l305, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l305, 12u32, 1i32)?;
                            l306 = l305;
                            l307 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l308 = s_i32_0;
                            ops::i32_store(vm, 0, l308, 0u32, l306)?;
                            ops::i64_store(vm, 0, l308, 8u32, l307)?;
                            l309 = l308;
                            l310 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l311 = s_i32_0;
                            ops::i32_store8(vm, 0, l311, 0u32, l304)?;
                            ops::i32_store(vm, 0, l311, 4u32, l309)?;
                            ops::i32_store8(vm, 0, l311, 8u32, l310)?;
                            l312 = l311;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l312);
                        } else {
                        }
                    }
                }
            }
            l113 = ops::i64_add(l113, 4i64);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l112, host)?;
    l313 = s_i32_0;
    l314 = l14;
    s_i32_0 = ops::i32_load8_u(vm, 0, l314, 0u32)?;
    'blk_45: {
        if ops::i32_eqz(s_i32_0) != 0 {
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l314, 8u32)?;
            l315 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l313, 4u32)?;
            'blk_46: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), l315) != 0 {
                    l316 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l317 = s_i32_0;
                    ops::i32_store(vm, 0, l317, 0u32, ops::i32_add(l317, 16i32))?;
                    ops::i32_store(vm, 0, l317, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l317, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l317, 12u32, 1i32)?;
                    l318 = l317;
                    l319 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l320 = s_i32_0;
                    ops::i32_store(vm, 0, l320, 0u32, l318)?;
                    ops::i64_store(vm, 0, l320, 8u32, l319)?;
                    l321 = l320;
                    l322 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l323 = s_i32_0;
                    ops::i32_store8(vm, 0, l323, 0u32, l316)?;
                    ops::i32_store(vm, 0, l323, 4u32, l321)?;
                    ops::i32_store8(vm, 0, l323, 8u32, l322)?;
                    l324 = l323;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l324);
                } else {
                }
            }
        }
    }
    l325 = 1i32;
    l326 = l313;
    l327 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l328 = s_i32_0;
    ops::i32_store(vm, 0, l328, 0u32, l326)?;
    ops::i64_store(vm, 0, l328, 8u32, l327)?;
    l329 = l328;
    l330 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l331 = s_i32_0;
    ops::i32_store8(vm, 0, l331, 0u32, l325)?;
    ops::i32_store(vm, 0, l331, 4u32, l329)?;
    ops::i32_store8(vm, 0, l331, 8u32, l330)?;
    l332 = l331;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l332);
    }

    #[inline(never)]
    pub fn f_d4494bd59fc8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l4, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l4, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_4: {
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
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l4, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eq(l4, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_12: {
                                if ops::i32_eq(l4, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eq(l4, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l4, s_i32_1);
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
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_c5a874d9a922(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l3 = 1i64;
            l4 = ops::i64_add(l1, 1i64);
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = ops::i64_extend_i32_u(s_i32_0);
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    'blk_4: {
                        if ops::i64_gt_u(l3, 0i64) != 0 {
                            s_i32_0 = ops::i64_lt_u(l4, l5);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                    l6 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            'blk_6: {
                                if ops::i64_ge_u(ops::i64_add(l4, 1i64), l5) != 0 {
                                    l7 = 0i32;
                                    l8 = 0i64;
                                    l9 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l10 = s_i32_0;
                                    ops::i32_store8(vm, 0, l10, 0u32, l7)?;
                                    ops::i64_store(vm, 0, l10, 8u32, l8)?;
                                    ops::i32_store8(vm, 0, l10, 16u32, l9)?;
                                    l11 = l10;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l11);
                                } else {
                                }
                            }
                            l4 = ops::i64_add(l4, 2i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l6, s_i32_1) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                                    'blk_8: {
                                        if ops::i32_eq(l6, s_i32_1) != 0 {
                                            l3 = ops::i64_sub(l3, 1i64);
                                            l4 = ops::i64_add(l4, 1i64);
                                        } else {
                                            l4 = ops::i64_add(l4, 1i64);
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
            'blk_9: {
                if ops::i64_ne(l3, 0i64) != 0 {
                    l12 = 0i32;
                    l13 = 0i64;
                    l14 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l12)?;
                    ops::i64_store(vm, 0, l15, 8u32, l13)?;
                    ops::i32_store8(vm, 0, l15, 16u32, l14)?;
                    l16 = l15;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l16);
                } else {
                }
            }
            l17 = 1i32;
            l18 = l4;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
            ops::i64_store(vm, 0, l20, 8u32, l18)?;
            ops::i32_store8(vm, 0, l20, 16u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = 0i32;
            l24 = 0i64;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 8u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l23)?;
            ops::i64_store(vm, 0, l26, 8u32, l24)?;
            ops::i32_store8(vm, 0, l26, 16u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l28 = s_i32_0;
    l29 = 1i32;
    s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
    l30 = s_i64_0;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i64_store(vm, 0, l32, 8u32, l30)?;
    ops::i32_store8(vm, 0, l32, 16u32, l31)?;
    l33 = l32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l33);
    }

}
