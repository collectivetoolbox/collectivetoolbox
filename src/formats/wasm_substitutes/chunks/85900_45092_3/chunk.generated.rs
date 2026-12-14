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

//! Generated native Rust WebAssembly substitute chunk `85900_45092_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_b9345cd2df92(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                if l5 != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l6 = s_i32_0;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, l2, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                if l5 != 0 {
                    s_i32_0 = 4i32;
                } else {
                    s_i32_0 = 3i32;
                }
            }
            l7 = s_i32_0;
            return Ok(l7);
        } else {
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_46eab8a41b0c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l2;
            l5 = 1i32;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store8(vm, 0, l9, 5u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l12 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l17, host)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l17, host)?;
                        l11 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, l17, host)?;
                    } else {
                    }
                }
            }
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l18 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l12, l18, host)?;
            l19 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l18, 1i64, host)?;
            l18 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l19, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l2, s_i32_1, 1i32, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l21 = l2;
                    l22 = 0i32;
                    l23 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l25, 4u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 5u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l27, host)?;
                    l28 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    'blk_10: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l28, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l29 = l2;
                            l30 = 1i32;
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, l29)?;
                            ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                            ops::i32_store8(vm, 0, l34, 5u32, l31)?;
                            ops::i32_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            return Ok(l35);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l27, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l27, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l36 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l37 = l2;
                            l38 = 1i32;
                            l39 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            l41 = l40;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, l37)?;
                            ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                            ops::i32_store8(vm, 0, l42, 5u32, l39)?;
                            ops::i32_store(vm, 0, l42, 8u32, l41)?;
                            l43 = l42;
                            return Ok(l43);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l27, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l27, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    l46 = s_i32_0;
                    l47 = 0i32;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l47, l46) != 0 {
                                break 'blk_13;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                            l48 = s_i32_0;
                            'blk_15: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l48, host)?;
                                'blk_16: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, l48, host)?;
                                        l11 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l12, l48, host)?;
                                    } else {
                                    }
                                }
                            }
                            l47 = ops::i32_add(l47, 1i32);
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                } else {
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l49 = l2;
    l50 = 1i32;
    l51 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l53 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, l49)?;
    ops::i32_store8(vm, 0, l54, 4u32, l50)?;
    ops::i32_store8(vm, 0, l54, 5u32, l51)?;
    ops::i32_store(vm, 0, l54, 8u32, l53)?;
    l55 = l54;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_6adf7fe126cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, 0i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l11 = s_i32_0;
    l12 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l13 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l15)?;
    l14 = l16;
    l17 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l13, l17, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l18 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l17, 1i64, host)?;
            l17 = s_i64_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, 1i32, l18, 0i32, l10, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l20 = l12;
                    l21 = 0i32;
                    l22 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l20)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l21)?;
                    ops::i32_store8(vm, 0, l24, 5u32, l22)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l28 = s_i32_0;
            l29 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l29, l28) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                    l30 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                        l31 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l31, l11, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l32 = l12;
                                l33 = 1i32;
                                l34 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l35 = s_i32_0;
                                ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                l36 = l35;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l31, host)?;
                        'blk_9: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l31, host)?;
                                l14 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l31, host)?;
                            } else {
                            }
                        }
                    }
                    l29 = ops::i32_add(l29, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l12, s_i32_1, 0i32, l10, 1i32, l18, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l40 = l12;
                    l41 = 0i32;
                    l42 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l40)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l41)?;
                    ops::i32_store8(vm, 0, l44, 5u32, l42)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l48 = s_i32_0;
            l49 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l49, l48) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                    l50 = s_i32_0;
                    'blk_13: {
                        s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                        l51 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l51, l11, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                l52 = l12;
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
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l51, host)?;
                        'blk_15: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l51, host)?;
                                l14 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l51, host)?;
                            } else {
                            }
                        }
                    }
                    l49 = ops::i32_add(l49, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l59 = l12;
    l60 = 1i32;
    l61 = 0i32;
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
    pub fn f_b4b419b4ba39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = l2;
            l5 = 1i32;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store8(vm, 0, l9, 4u32, l5)?;
            ops::i32_store8(vm, 0, l9, 5u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l2;
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store8(vm, 0, l16, 5u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l18 = l2;
            l19 = 1i32;
            l20 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store8(vm, 0, l23, 5u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, l3, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l26 = l2;
                    l27 = 0i32;
                    l28 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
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
            l32 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    l33 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                    'blk_8: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l33, 0i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l32 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            l34 = l2;
            l35 = 1i32;
            l36 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l34)?;
            ops::i32_store8(vm, 0, l39, 4u32, l35)?;
            ops::i32_store8(vm, 0, l39, 5u32, l36)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.deduct_1(host)?;
            return Ok(l40);
        } else {
        }
    }
    l41 = l2;
    l42 = 1i32;
    l43 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l46 = s_i32_0;
    ops::i32_store(vm, 0, l46, 0u32, l41)?;
    ops::i32_store8(vm, 0, l46, 4u32, l42)?;
    ops::i32_store8(vm, 0, l46, 5u32, l43)?;
    ops::i32_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_fd398b22cae6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l5;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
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
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l5;
            l13 = 1i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store8(vm, 0, l17, 5u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    l19 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l2, l19, host)?;
    l20 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l2, l20, l3, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l21 = l5;
            l22 = 1i32;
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
            ops::i32_store(vm, 0, l26, 0u32, l21)?;
            ops::i32_store8(vm, 0, l26, 4u32, l22)?;
            ops::i32_store8(vm, 0, l26, 5u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l20, 1i64, host)?;
    l28 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, l28, host)?;
    l29 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l2, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l5;
            l32 = 1i32;
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l31)?;
            ops::i32_store8(vm, 0, l36, 4u32, l32)?;
            ops::i32_store8(vm, 0, l36, 5u32, l33)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l30, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l2, s_i64_1, host)?;
    l38 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_6: {
        if ops::i64_lt_u(l38, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l2, l38, l3, host)?;
            l39 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, s_i32_1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l40 = l5;
                    l41 = 1i32;
                    l42 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l40)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l41)?;
                    ops::i32_store8(vm, 0, l45, 5u32, l42)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l2, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l48 = l5;
            vm.deduct_1(host)?;
            l49 = 0i32;
            l50 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l48)?;
            ops::i32_store8(vm, 0, l52, 4u32, l49)?;
            ops::i32_store8(vm, 0, l52, 5u32, l50)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_5 = ops::i32_load8_u(vm, 0, l47, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 11usize, l2, 1i64, l19, l28, l29, s_i32_5, host)?;
    l54 = s_i32_0;
    l55 = l5;
    l56 = 1i32;
    l57 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
    l59 = l58;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, l55)?;
    ops::i32_store8(vm, 0, l60, 4u32, l56)?;
    ops::i32_store8(vm, 0, l60, 5u32, l57)?;
    ops::i32_store(vm, 0, l60, 8u32, l59)?;
    l61 = l60;
    return Ok(l61);
    }

    #[inline(never)]
    pub fn f_612accd443e8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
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
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, 1i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l4;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store8(vm, 0, l16, 5u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l19 = l4;
            l20 = 1i32;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l18, 0i64, host)?;
    l26 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, s_i32_1, host)?;
    l27 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l27) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, l26, s_i32_2, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l29 = l4;
                    l30 = 0i32;
                    l31 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l33, 4u32, l30)?;
                    ops::i32_store8(vm, 0, l33, 5u32, l31)?;
                    ops::i32_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l34));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 5u32)?;
            l27 = s_i32_0;
        } else {
        }
    }
    'blk_7: {
        if l27 != 0 {
            let __t0 = l4;
            let __t1 = l1;
            let __t2 = l18;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 12usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, s_i32_1, host)?;
    l35 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, s_i32_1, host)?;
    l36 = s_i32_0;
    'blk_8: {
        if ops::i32_eqz(l35) != 0 {
            'blk_9: {
                if ops::i32_eqz(l36) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l26, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, l26, s_i32_2, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l38 = l4;
                    l39 = 0i32;
                    l40 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    vm.deduct_1(host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l39)?;
                    ops::i32_store8(vm, 0, l42, 5u32, l40)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 5u32)?;
            l35 = s_i32_0;
            'blk_12: {
                if ops::i32_eqz(l35) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, l26, s_i32_2, host)?;
                    l44 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l45 = l4;
                            l46 = 0i32;
                            l47 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l49, 4u32, l46)?;
                            ops::i32_store8(vm, 0, l49, 5u32, l47)?;
                            ops::i32_store(vm, 0, l49, 8u32, l48)?;
                            l50 = l49;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
                    l36 = s_i32_0;
                } else {
                }
            }
        } else {
        }
    }
    l51 = l18;
    'blk_14: {
        if l35 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l36;
        }
    }
    vm.deduct_1(host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l18, 1i64, host)?;
            l52 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l18, l52, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l52, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l18, s_i64_1, host)?;
                    l53 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l54 = l4;
                            l55 = 1i32;
                            l56 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l54)?;
                            ops::i32_store8(vm, 0, l59, 4u32, l55)?;
                            ops::i32_store8(vm, 0, l59, 5u32, l56)?;
                            ops::i32_store(vm, 0, l59, 8u32, l58)?;
                            l60 = l59;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l60));
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l53, 8u32)?;
                    l52 = s_i64_0;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l52, 1i64, host)?;
                    l52 = s_i64_0;
                }
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l18, l52, host)?;
                    l52 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    'blk_21: {
                        if ops::i64_ge_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l18, l52, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 16usize, l18, l52, s_i32_2, s_i32_3, host)?;
                    l52 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l18, l52, host)?;
            l52 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
            l61 = s_i64_0;
            'blk_23: {
                if ops::i64_ge_u(l52, l61) != 0 {
                    l62 = l4;
                    l63 = 1i32;
                    l64 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l67, 4u32, l63)?;
                    ops::i32_store8(vm, 0, l67, 5u32, l64)?;
                    ops::i32_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l68));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 18usize, l18, l52, l61, host)?;
            l51 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    l69 = ops::i64_extend_i32_u(s_i32_0);
    'blk_24: {
        if ops::i64_lt_u(l69, 6i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l51, 0i64, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l69, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l51, s_i64_1, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l51, 1i64, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l70 = l4;
            l71 = 1i32;
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l70)?;
            ops::i32_store8(vm, 0, l75, 4u32, l71)?;
            ops::i32_store8(vm, 0, l75, 5u32, l72)?;
            ops::i32_store(vm, 0, l75, 8u32, l74)?;
            l76 = l75;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l51, 2i64, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
    l77 = ops::i32_eqz(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l51, 2i64, host)?;
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
    'blk_28: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l79 = l4;
            l80 = 1i32;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l84 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l84, 0u32, l79)?;
            ops::i32_store8(vm, 0, l84, 4u32, l80)?;
            ops::i32_store8(vm, 0, l84, 5u32, l81)?;
            ops::i32_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
        } else {
        }
    }
    'blk_29: {
        if l77 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l86 = l4;
            l87 = 1i32;
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l86)?;
            ops::i32_store8(vm, 0, l91, 4u32, l87)?;
            ops::i32_store8(vm, 0, l91, 5u32, l88)?;
            ops::i32_store(vm, 0, l91, 8u32, l90)?;
            l92 = l91;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l92));
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l78, 8u32)?;
    l93 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l51, l93, host)?;
    l94 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l51, l94, host)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
    'blk_31: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l96 = l4;
            l97 = 1i32;
            vm.deduct_1(host)?;
            l98 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l96)?;
            ops::i32_store8(vm, 0, l101, 4u32, l97)?;
            ops::i32_store8(vm, 0, l101, 5u32, l98)?;
            ops::i32_store(vm, 0, l101, 8u32, l100)?;
            l102 = l101;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l102));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l95, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l51, s_i64_1, host)?;
    vm.deduct_1(host)?;
    l103 = s_i64_0;
    'blk_32: {
        if ops::i64_ge_u(l103, l69) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l51, l103, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_33: {
        if s_i32_0 != 0 {
            l104 = l4;
            l105 = 1i32;
            l106 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, l104)?;
            ops::i32_store8(vm, 0, l109, 4u32, l105)?;
            ops::i32_store8(vm, 0, l109, 5u32, l106)?;
            ops::i32_store(vm, 0, l109, 8u32, l108)?;
            l110 = l109;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l110));
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l103, 1i64, host)?;
    l111 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l51, l111, host)?;
    l112 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l51, l112, host)?;
    l113 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 0u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l114 = l4;
            l115 = 1i32;
            l116 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            l118 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, l114)?;
            ops::i32_store8(vm, 0, l119, 4u32, l115)?;
            ops::i32_store8(vm, 0, l119, 5u32, l116)?;
            ops::i32_store(vm, 0, l119, 8u32, l118)?;
            l120 = l119;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l113, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 13usize, l51, s_i64_1, host)?;
    l121 = s_i64_0;
    'blk_35: {
        if ops::i64_lt_u(l121, l69) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l51, l121, l2, host)?;
            l122 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l122, s_i32_1, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l122, s_i32_1, host)?;
                }
            }
            'blk_37: {
                if s_i32_0 != 0 {
                    l123 = l4;
                    l124 = 1i32;
                    l125 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    l127 = l126;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, l123)?;
                    ops::i32_store8(vm, 0, l128, 4u32, l124)?;
                    ops::i32_store8(vm, 0, l128, 5u32, l125)?;
                    ops::i32_store(vm, 0, l128, 8u32, l127)?;
                    l129 = l128;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l129));
                } else {
                }
            }
        } else {
        }
    }
    l130 = l35;
    'blk_38: {
        if ops::i32_eqz(l130) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l4, l51, host)?;
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 4u32)?;
            'blk_39: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l132 = l4;
                    l133 = 0i32;
                    l134 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l131, 8u32)?;
                    l135 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store(vm, 0, l136, 0u32, l132)?;
                    ops::i32_store8(vm, 0, l136, 4u32, l133)?;
                    ops::i32_store8(vm, 0, l136, 5u32, l134)?;
                    ops::i32_store(vm, 0, l136, 8u32, l135)?;
                    l137 = l136;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l131, 5u32)?;
            l130 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 25usize, l51, l93, l94, l111, l112, l130, host)?;
    l138 = s_i32_0;
    l139 = l4;
    l140 = 1i32;
    l141 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
    l143 = l142;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l144 = s_i32_0;
    ops::i32_store(vm, 0, l144, 0u32, l139)?;
    ops::i32_store8(vm, 0, l144, 4u32, l140)?;
    ops::i32_store8(vm, 0, l144, 5u32, l141)?;
    ops::i32_store(vm, 0, l144, 8u32, l143)?;
    l145 = l144;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l145));
    }

    #[inline(never)]
    pub fn f_612accd443e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_612accd443e8_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9fd8b7a44181_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    let __t0 = s_i32_0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_9fd8b7a44181(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9fd8b7a44181_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6c8a1c3df591(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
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
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_481ad7182104(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 64i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l4, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 28u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l10 = s_i32_0;
            l11 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l11, l10) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
                    l12 = s_i32_0;
                    'blk_7: {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l12, host)?;
                        l13 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l2, l13, host)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
                        l15 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l14, host)?;
                        l16 = l12;
                        l17 = l6;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l18 = s_i32_1;
                        ops::i32_store(vm, 0, l18, 0u32, l16)?;
                        ops::i64_store(vm, 0, l18, 8u32, l17)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l15, l18, host)?;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l2, l13, s_i32_2, host)?;
                    }
                    l11 = ops::i32_add(l11, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l20 = s_i32_0;
    l21 = 0i64;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l1)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, 0i32, l1, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 20u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l25 = 0i64;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l25, l1)) != 0 {
                                break 'blk_12;
                            }
                            'blk_14: {
                                if ops::i64_ne(l21, l25) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l25, host)?;
                                    l26 = s_i32_0;
                                    l27 = 0i32;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                            'blk_16: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l27 = 1i32;
                                        } else {
                                        }
                                    }
                                    'blk_18: {
                                        if ops::i32_eqz(l27) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l22, 20u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                                    'blk_21: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l0, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        }
                                                    }
                                                }
                                            }
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    l27 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_23: {
                                        if l27 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l23, l25, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 17usize, l23, l25, 1i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 18usize, l24, l25, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 1i64, host)?;
                            l25 = s_i64_0;
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l22, 32u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l30 = s_i32_0;
            l31 = 0i32;
            'blk_25: {
                'blk_26: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l31, l30) != 0 {
                        break 'blk_25;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
                    l32 = s_i32_0;
                    'blk_27: {
                        s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l32, host)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l19, s_i64_1, host)?;
                        l33 = s_i32_0;
                        l34 = 0i32;
                        l35 = l33;
                        s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                        l36 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                        l37 = s_i32_0;
                        l38 = 0i32;
                        'blk_28: {
                            'blk_29: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l38, l37) != 0 {
                                    break 'blk_28;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
                                l39 = s_i32_0;
                                'blk_30: {
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l32, host)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = ops::i64_load(vm, 0, l39, 8u32)?;
                                            s_i32_0 = ops::i64_eq(s_i64_0, l21);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_32: {
                                        if s_i32_0 != 0 {
                                            l34 = 1i32;
                                            break 'blk_28;
                                        } else {
                                        }
                                    }
                                }
                                l38 = ops::i32_add(l38, 1i32);
                                continue 'blk_29;
                                break 'blk_29;
                            }
                        }
                        'blk_33: {
                            if ops::i32_eqz(l34) != 0 {
                                l40 = l33;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                                l41 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                l42 = s_i32_0;
                                l43 = 0i32;
                                'blk_34: {
                                    'blk_35: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l43, l42) != 0 {
                                            break 'blk_34;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l41, ops::i32_mul(l43, 4i32)), 0u32)?;
                                        l44 = s_i32_0;
                                        'blk_36: {
                                            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l32, host)?;
                                            'blk_37: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l44, 8u32)?;
                                                    l45 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l23, l45, host)?;
                                                    'blk_38: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 17usize, l23, l45, 1i32, host)?;
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 18usize, l24, l45, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l43 = ops::i32_add(l43, 1i32);
                                        continue 'blk_35;
                                        break 'blk_35;
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l31 = ops::i32_add(l31, 1i32);
                    continue 'blk_26;
                    break 'blk_26;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l20, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l21, 1i64, host)?;
            l21 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l20, host)?;
    l46 = s_i32_0;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_40d30e3f98b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 28u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l11, host)?;
                l6 = s_i32_0;
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l12 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l12, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l18, host)?;
                l13 = s_i32_0;
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 3u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l20 = s_i32_0;
    l21 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 3u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l19 = 1i32;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l20 = 1i32;
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l25, 36u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l25, 20u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                l28 = s_i32_0;
                l29 = 0i32;
                'blk_12: {
                    'blk_13: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l29, l28) != 0 {
                            break 'blk_12;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                        l30 = s_i32_0;
                        'blk_14: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l30, host)?;
                            l3 = s_i32_0;
                        }
                        l29 = ops::i32_add(l29, 1i32);
                        continue 'blk_13;
                        break 'blk_13;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l25, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l25, 28u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_0;
                l34 = 0i32;
                'blk_15: {
                    'blk_16: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l34, l33) != 0 {
                            break 'blk_15;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
                        l35 = s_i32_0;
                        'blk_17: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l35, host)?;
                            'blk_18: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l35, host)?;
                                    l6 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, l35, host)?;
                                } else {
                                }
                            }
                        }
                        l34 = ops::i32_add(l34, 1i32);
                        continue 'blk_16;
                        break 'blk_16;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 32u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                l38 = s_i32_0;
                l39 = 0i32;
                'blk_19: {
                    'blk_20: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l39, l38) != 0 {
                            break 'blk_19;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
                        l40 = s_i32_0;
                        'blk_21: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l40, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l40, host)?;
                                    l13 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l12, l40, host)?;
                                } else {
                                }
                            }
                        }
                        l39 = ops::i32_add(l39, 1i32);
                        continue 'blk_20;
                        break 'blk_20;
                    }
                }
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l19) != 0 {
            s_i32_0 = l20;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
    l43 = s_i32_0;
    l44 = l19;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l49 = s_i32_0;
    l50 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l51 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l12, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
    l57 = s_i32_0;
    ops::i32_store8(vm, 0, l57, 0u32, l41)?;
    ops::i32_store8(vm, 0, l57, 1u32, l42)?;
    ops::i32_store8(vm, 0, l57, 2u32, l43)?;
    ops::i32_store8(vm, 0, l57, 3u32, l44)?;
    ops::i32_store8(vm, 0, l57, 4u32, l45)?;
    ops::i32_store8(vm, 0, l57, 5u32, l46)?;
    ops::i32_store(vm, 0, l57, 8u32, l47)?;
    ops::i32_store(vm, 0, l57, 12u32, l48)?;
    ops::i32_store(vm, 0, l57, 16u32, l49)?;
    ops::i32_store(vm, 0, l57, 20u32, l50)?;
    ops::i32_store(vm, 0, l57, 24u32, l51)?;
    ops::i32_store(vm, 0, l57, 28u32, l52)?;
    ops::i32_store(vm, 0, l57, 32u32, l53)?;
    ops::i32_store(vm, 0, l57, 36u32, l54)?;
    ops::i32_store(vm, 0, l57, 40u32, l56)?;
    l58 = l57;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_773fe50b5b26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 128i64, host)?;
    l3 = s_i32_0;
    l4 = l2;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 9u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l8, 10u32)?;
                        'blk_5: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, s_i32_1, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                l9 = s_i32_0;
                'blk_6: {
                    if l9 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
                    }
                }
                l10 = s_i32_0;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l10, host)?;
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_d30ab8788f58(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, 0i32, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l4, host)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l11, 32u32)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                l14 = s_i32_0;
                l15 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l15, l14) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
                        l16 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l16, host)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l17 = 0i64;
                                    'blk_8: {
                                        'blk_9: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l17, l4)) != 0 {
                                                break 'blk_8;
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l17, host)?;
                                            l18 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
                                            'blk_10: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l16, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l5, l17, host)?;
                                                    'blk_12: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 7usize, l5, l17, 1i32, host)?;
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l6, l17, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l17, 1i64, host)?;
                                            l17 = s_i64_0;
                                            continue 'blk_9;
                                            break 'blk_9;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l15 = ops::i32_add(l15, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l19 = 0i64;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_13;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l6, l19, host)?;
            l20 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l19, 1i64, host)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l23 = s_i32_0;
            l24 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l24, l23) != 0 {
                        break 'blk_15;
                    }
                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 8i32)), 0u32)?;
                    l25 = s_i64_0;
                    'blk_17: {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l25, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                        'blk_18: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l5, l25, host)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_19: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 7usize, l5, l25, 1i32, host)?;
                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l6, l25, host)?;
                            } else {
                            }
                        }
                    }
                    l24 = ops::i32_add(l24, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l26 = s_i32_0;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_ddaa787f8f24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, 0i32, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l0, host)?;
    l6 = s_i32_0;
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
            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 8i32)), 0u32)?;
            l10 = s_i64_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l2, l10, host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l10, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l4, l10, 1i32, host)?;
                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l5, l10, host)?;
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l5, l11, host)?;
            l12 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l11, 1i64, host)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l15 = s_i32_0;
            l16 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l16, l15) != 0 {
                        break 'blk_8;
                    }
                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 8i32)), 0u32)?;
                    l17 = s_i64_0;
                    'blk_10: {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l2, l17, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l17, host)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_12: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l4, l17, 1i32, host)?;
                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l5, l17, host)?;
                            } else {
                            }
                        }
                    }
                    l16 = ops::i32_add(l16, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_e91f688bedf1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = -1i64;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, l2, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, l4, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l4)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l9, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i64_i64_i32_i32_ret_i32(vm, c_map, 5usize, l9, l4, l2, l5, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l12 = s_i32_0;
                    l13 = 0i32;
                    'blk_4: {
                        'blk_5: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l13, l12) != 0 {
                                break 'blk_4;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 8i32)), 0u32)?;
                            l14 = s_i64_0;
                            'blk_6: {
                                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l7, l14, host)?;
                                l15 = s_i64_0;
                                s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l15, 1i64, host)?;
                                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l7, l14, s_i64_2, host)?;
                                'blk_7: {
                                    if ops::i64_eq(l15, 0i64) != 0 {
                                        dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l8, l14, l9, host)?;
                                    } else {
                                    }
                                }
                            }
                            l13 = ops::i32_add(l13, 1i32);
                            continue 'blk_5;
                            break 'blk_5;
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, 0i32, l4, host)?;
    l17 = s_i32_0;
    l18 = 0i64;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l18, l4)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l18, host)?;
            l19 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l7, l18, host)?;
            l20 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l8, l18, host)?;
            l21 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 5u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l6, l18, host)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            'blk_12: {
                                if ops::i64_eq(l20, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l21, l3);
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
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l21, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                    'blk_14: {
                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 8usize, l16, l18, l21, host)?;
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l17, l18, 1i32, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l18, 1i64, host)?;
            l18 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, l4, host)?;
    l23 = s_i32_0;
    l24 = 0i64;
    'blk_15: {
        'blk_16: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l24, l4)) != 0 {
                break 'blk_15;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l17, l24, host)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l24, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
                    l26 = s_i32_0;
                    l27 = 0i64;
                    'blk_18: {
                        'blk_19: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l27, l4)) != 0 {
                                break 'blk_18;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l16, l27, host)?;
                            'blk_20: {
                                if ops::i64_eq(s_i64_0, l24) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l27, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l26, s_i32_1, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l27, 1i64, host)?;
                            l27 = s_i64_0;
                            continue 'blk_19;
                            break 'blk_19;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                    'blk_21: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l23, l25, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l26, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l25, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l23, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l24, 1i64, host)?;
            l24 = s_i64_0;
            continue 'blk_16;
            break 'blk_16;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l23, host)?;
    l28 = s_i32_0;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_a41c974603e2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, l1, host)?;
            l5 = s_i32_0;
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l4, 1i32, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 8i64, host)?;
            l6 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l4, host)?;
            l7 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_3;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l6, l7, host)?;
                    l8 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l2, l8, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l11 = s_i32_0;
                    l12 = 0i32;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l12, l11) != 0 {
                                break 'blk_5;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 8i32)), 0u32)?;
                            l13 = s_i64_0;
                            'blk_7: {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l5, l13, host)?;
                                'blk_8: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l13, 1i32, host)?;
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l13, host)?;
                                    } else {
                                    }
                                }
                            }
                            l12 = ops::i32_add(l12, 1i32);
                            continue 'blk_6;
                            break 'blk_6;
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l3, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_4c59d9a5d550(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -1i64;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, 0i32, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l2, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l3, l6, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                    l8 = s_i32_0;
                    l9 = l6;
                    'blk_4: {
                        'blk_5: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l2)) != 0 {
                                break 'blk_4;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l9, host)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l3, l9, host)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l7, l9, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l10, l6, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l4, l9, 1i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l8, l9, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l9, 1i64, host)?;
                            l9 = s_i64_0;
                            continue 'blk_5;
                            break 'blk_5;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l8, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_9: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, s_i32_1, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                            l12 = l13;
                            l14 = l1;
                            l15 = l1;
                            l16 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                            l17 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                            l18 = s_i32_0;
                            l19 = 0i32;
                            'blk_10: {
                                'blk_11: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l19, l18) != 0 {
                                        break 'blk_10;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 8i32)), 0u32)?;
                                    l20 = s_i64_0;
                                    'blk_12: {
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l20, host)?;
                                        l21 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                                        'blk_13: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = ops::i32_load(vm, 0, l21, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l12, s_i32_1, host)?;
                                                l12 = s_i32_0;
                                                'blk_14: {
                                                    if ops::i64_eq(l14, l1) != 0 {
                                                        l14 = l20;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
                                        'blk_15: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i64_eq(l15, l1);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_16: {
                                            if s_i32_0 != 0 {
                                                l15 = l20;
                                            } else {
                                            }
                                        }
                                    }
                                    l19 = ops::i32_add(l19, 1i32);
                                    continue 'blk_11;
                                    break 'blk_11;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                            'blk_17: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                                    l22 = l11;
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    l24 = s_i32_0;
                                    l25 = 0i32;
                                    'blk_18: {
                                        'blk_19: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l25, l24) != 0 {
                                                break 'blk_18;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 8i32)), 0u32)?;
                                            l26 = s_i64_0;
                                            'blk_20: {
                                                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l26, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, s_i32_1, host)?;
                                            }
                                            l25 = ops::i32_add(l25, 1i32);
                                            continue 'blk_19;
                                            break 'blk_19;
                                        }
                                    }
                                } else {
                                    'blk_21: {
                                        if ops::i64_eq(l14, l1) != 0 {
                                            'blk_22: {
                                                if ops::i64_ne(l15, l1) != 0 {
                                                    s_i64_0 = l15;
                                                } else {
                                                    s_i64_0 = l6;
                                                }
                                            }
                                            l14 = s_i64_0;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l14, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l28 = s_i32_0;
                                    l29 = l11;
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                                    l30 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    l31 = s_i32_0;
                                    l32 = 0i32;
                                    'blk_23: {
                                        'blk_24: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l32, l31) != 0 {
                                                break 'blk_23;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 8i32)), 0u32)?;
                                            l33 = s_i64_0;
                                            'blk_25: {
                                                'blk_26: {
                                                    if ops::i64_ne(l33, l14) != 0 {
                                                        s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l33, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l28, s_i32_1, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l32 = ops::i32_add(l32, 1i32);
                                            continue 'blk_24;
                                            break 'blk_24;
                                        }
                                    }
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l28, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l27, s_i32_2, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l34 = s_i32_0;
    return Ok(l34);
    }

    #[inline(never)]
    pub fn f_053205d29a06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l4 = s_i32_0;
            l5 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l7) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
                    l9 = s_i32_0;
                    'blk_4: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l9, host)?;
                        l4 = s_i32_0;
                    }
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l12 = s_i32_0;
            l13 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                    l14 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l14, host)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l14, host)?;
                                l2 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l15 = l2;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_11: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l20, host)?;
                'blk_12: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l20, host)?;
                        l2 = s_i32_0;
                    } else {
                    }
                }
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l21 = l2;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_456d58a6d74d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                    return Ok(l5);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l6 = 0i32;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_3ea40b825949(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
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
    'blk_1: {
        if ops::i64_lt_u(l5, l2) != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_eq(l5, l2) != 0 {
            l7 = 0i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
    l10 = s_i32_0;
    l11 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l15, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l16 = 1i32;
                        return Ok(l16);
                    } else {
                    }
                }
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    'blk_7: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l17 = 0i32;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l9, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l18 = 0i32;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l2, l9, host)?;
    l19 = ops::i32_eqz(s_i32_0);
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_9de7ebb8d266(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, 1i64, host)?;
    l6 = s_i64_0;
    l7 = 0i32;
    l8 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l11) != 0 {
                        break 'blk_4;
                    }
                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 8i32)), 0u32)?;
                    l13 = s_i64_0;
                    'blk_6: {
                        'blk_7: {
                            if ops::i64_eq(l13, l6) != 0 {
                                l7 = 1i32;
                                break 'blk_4;
                            } else {
                            }
                        }
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            'blk_8: {
                if l7 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l8, 1i64, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l3, host)?;
    l14 = s_i32_0;
    l15 = 0i64;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, l3)) != 0 {
                break 'blk_9;
            }
            'blk_11: {
                if ops::i64_lt_u(l15, l2) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l15, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l14, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, 0i32, l3, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 8i64, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l15, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l4, l15, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                    l23 = s_i32_0;
                    l24 = 0i32;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l24, l23) != 0 {
                                break 'blk_12;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 8i32)), 0u32)?;
                            l25 = s_i64_0;
                            'blk_14: {
                                s_i32_0 = dispatch.call_p_i32_i64_i64_i32_i32_i64_ret_i32(vm, c_map, 9usize, l1, l2, l15, l19, l20, l25, host)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l16, l25, 1i32, host)?;
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l17, l25, host)?;
                                    } else {
                                    }
                                }
                            }
                            l24 = ops::i32_add(l24, 1i32);
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                    'blk_16: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l26 = l2;
                            'blk_17: {
                                'blk_18: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l26, l15)) != 0 {
                                        break 'blk_17;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l16, l26, host)?;
                                    'blk_19: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l26, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 12u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l19, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l16, l26, 1i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l17, l26, host)?;
                                        } else {
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 1i64, host)?;
                                    l26 = s_i64_0;
                                    continue 'blk_18;
                                    break 'blk_18;
                                }
                            }
                        } else {
                        }
                    }
                    'blk_21: {
                        if ops::i64_eq(l15, l6) != 0 {
                            s_i32_0 = ops::i32_eqz(l7);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l27 = 0i64;
                            'blk_23: {
                                'blk_24: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l27, l6)) != 0 {
                                        break 'blk_23;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l16, l27, host)?;
                                    'blk_25: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l16, l27, 1i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l17, l27, host)?;
                                        } else {
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l27, 1i64, host)?;
                                    l27 = s_i64_0;
                                    continue 'blk_24;
                                    break 'blk_24;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l17, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l14, s_i32_1, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l15, 1i64, host)?;
            l15 = s_i64_0;
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l14, host)?;
    l28 = s_i32_0;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_c2e0174cf9a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = -1i64;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l4 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l4, host)?;
                l4 = s_i32_0;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l4, host)?;
                l4 = s_i32_0;
            }
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l15 = s_i32_0;
    l16 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load(vm, 0, l20, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l20, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l4, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l20, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, s_i32_2, l21, l22, host)?;
                l23 = s_i32_0;
                l24 = l20;
                l25 = l21;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l26 = s_i32_1;
                vm.memory_copy(0, 0, l26, l24, 44i32, host)?;
                ops::i32_store(vm, 0, l26, 24u32, l25)?;
                l27 = l26;
                l28 = l23;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l29 = s_i32_1;
                vm.memory_copy(0, 0, l29, l27, 44i32, host)?;
                ops::i32_store(vm, 0, l29, 40u32, l28)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l29, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l31 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64);
    'blk_10: {
        if l31 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, l0, host)?;
        } else {
            s_i32_0 = l30;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    'blk_11: {
        if l31 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l30, l32, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l32, host)?;
        }
    }
    l34 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, 0i32, l33, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, ops::i64_extend_i32_u(s_i32_0), 1024i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l36 = s_i32_0;
    l37 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, l33)) != 0 {
                break 'blk_12;
            }
            l38 = l3;
            l39 = 0i64;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l39, l33)) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l35, l39, host)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l40 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l34, l39, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                            l43 = s_i32_0;
                            l44 = 0i32;
                            'blk_17: {
                                'blk_18: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l44, l43) != 0 {
                                        break 'blk_17;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 8i32)), 0u32)?;
                                    l45 = s_i64_0;
                                    'blk_19: {
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l35, l45, host)?;
                                        'blk_20: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l40 = 0i32;
                                                break 'blk_17;
                                            } else {
                                            }
                                        }
                                    }
                                    l44 = ops::i32_add(l44, 1i32);
                                    continue 'blk_18;
                                    break 'blk_18;
                                }
                            }
                            'blk_21: {
                                if l40 != 0 {
                                    l38 = l39;
                                    break 'blk_14;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l39, 1i64, host)?;
                    l39 = s_i64_0;
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            'blk_22: {
                if ops::i64_eq(l38, l3) != 0 {
                    l46 = 0i64;
                    'blk_23: {
                        'blk_24: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l46, l33)) != 0 {
                                break 'blk_23;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l35, l46, host)?;
                            'blk_25: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l32, l46, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l38 = l46;
                                    break 'blk_23;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l46, 1i64, host)?;
                            l46 = s_i64_0;
                            continue 'blk_24;
                            break 'blk_24;
                        }
                    }
                } else {
                }
            }
            'blk_27: {
                if ops::i64_eq(l38, l3) != 0 {
                    l47 = 0i64;
                    'blk_28: {
                        'blk_29: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l47, l33)) != 0 {
                                break 'blk_28;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l35, l47, host)?;
                            'blk_30: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l38 = l47;
                                    break 'blk_28;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l47, 1i64, host)?;
                            l47 = s_i64_0;
                            continue 'blk_29;
                            break 'blk_29;
                        }
                    }
                } else {
                }
            }
            'blk_31: {
                if ops::i64_eq(l38, l3) != 0 {
                    break 'blk_12;
                } else {
                }
            }
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 17usize, l35, l38, 1i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l32, l38, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 40u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l36, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    'blk_32: {
        if ops::i32_eqz(l31) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l36, l2, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
    l48 = s_i32_0;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_768c0215d935(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l9, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l12)?;
            ops::i32_store8(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l18 = l11;
            l19 = 1i32;
            l20 = l1;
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
    'blk_4: {
        if l2 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
        } else {
            s_i32_0 = l17;
        }
    }
    l23 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l10, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l9, s_i32_1, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l9, l25, l1, host)?;
    l26 = s_i32_0;
    l27 = l11;
    l28 = 1i32;
    l29 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l27)?;
    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_8da73491a389_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l2 = s_i32_0;
            ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
            ops::i32_store(vm, 0, l2, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l2, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l2, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l2, 24u32, 7152877792729788009i64)?;
            ops::i64_store(vm, 0, l2, 32u32, 7018141438800053844i64)?;
            ops::i32_store8(vm, 0, l2, 40u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            let __t1 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 3559568261499612485i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 7236850715538503734i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 8462385097624151404i64)?;
            ops::i32_store8(vm, 0, l6, 40u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            let __t2 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l5, 0i64, host)?;
    l7 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, s_i32_1, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l5, host)?;
            let __t3 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t3);
        } else {
        }
    }
    l8 = 0i32;
    l9 = 0i64;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, s_i32_1, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l5, 1i64, host)?;
            l9 = s_i64_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l8 = 2i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l5, 1i64, host)?;
                    l9 = s_i64_0;
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l5, l9, host)?;
    l10 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l5, s_i64_1, host)?;
    l11 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            s_i32_0 = ops::i64_ne(l11, ops::i64_extend_i32_u(s_i32_1));
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8030516494208479590i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 8245845062754858101i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 2334391233313467680i64)?;
            ops::i32_store8(vm, 0, l12, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l12, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 50u32, 113i32)?;
            ops::i32_store8(vm, 0, l12, 51u32, 117i32)?;
            ops::i32_store8(vm, 0, l12, 52u32, 101i32)?;
            ops::i32_store8(vm, 0, l12, 53u32, 115i32)?;
            ops::i32_store8(vm, 0, l12, 54u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
            let __t4 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t4);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l4, s_i32_1, l8, host)?;
    let __t5 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t5);
    }

    #[inline(never)]
    pub fn f_8da73491a389(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8da73491a389_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_34e499f3bfa3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l16: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, 0i64, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l4, l3) != 0 {
            l5 = l0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l2, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l0;
            l12 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l1, l4, l3, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l11)?;
            ops::i32_store8(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
    l16 = s_i64_0;
    'blk_3: {
        if ops::i64_ge_u(l16, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l16, l2, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = l0;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 60i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 44i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 44i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 2319692690148770848i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 7152877783871678049i64)?;
            ops::i64_store(vm, 0, l19, 40u32, 7955925642476335392i64)?;
            ops::i64_store(vm, 0, l19, 48u32, 7575111989269194272i64)?;
            ops::i32_store8(vm, 0, l19, 56u32, 110i32)?;
            ops::i32_store8(vm, 0, l19, 57u32, 112i32)?;
            ops::i32_store8(vm, 0, l19, 58u32, 117i32)?;
            ops::i32_store8(vm, 0, l19, 59u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l17)?;
            ops::i32_store8(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l16, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
    l23 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l1, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = l0;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 51i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l27, 24u32, 6998668901801159024i64)?;
            ops::i64_store(vm, 0, l27, 32u32, 2333783938056942694i64)?;
            ops::i64_store(vm, 0, l27, 40u32, 2333783937080572209i64)?;
            ops::i32_store8(vm, 0, l27, 48u32, 54i32)?;
            ops::i32_store8(vm, 0, l27, 49u32, 52i32)?;
            ops::i32_store8(vm, 0, l27, 50u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 4u32, l26)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l0, s_i32_1, host)?;
    l31 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l24, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, s_i64_1, host)?;
    l33 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l34 = s_i32_0;
    l35 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l1, l33, l3, host)?;
    l36 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_2ecfc9a05b94_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l4, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l4, 24u32, 5504919787791392868i64)?;
            ops::i64_store(vm, 0, l4, 32u32, 2329035451995018031i64)?;
            ops::i64_store(vm, 0, l4, 40u32, 8295742030116843373i64)?;
            ops::i32_store8(vm, 0, l4, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l4, 49u32, 114i32)?;
            ops::i32_store8(vm, 0, l4, 50u32, 101i32)?;
            ops::i32_store8(vm, 0, l4, 51u32, 97i32)?;
            ops::i32_store8(vm, 0, l4, 52u32, 109i32)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
        }
    }
    l5 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l5 = 1i32;
                    } else {
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l1, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                    l12 = s_i32_0;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
            l5 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l1, l5, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l14 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
    }

    #[inline(never)]
    pub fn f_2ecfc9a05b94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2ecfc9a05b94_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_41fd7b3d6641_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l5 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 5u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 8316213806932522101i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7453010377923194144i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 2338616625293586208i64)?;
            ops::i64_store(vm, 0, l7, 48u32, 7163375852442361953i64)?;
            ops::i32_store8(vm, 0, l7, 56u32, 32i32)?;
            ops::i32_store8(vm, 0, l7, 57u32, 49i32)?;
            ops::i32_store8(vm, 0, l7, 58u32, 45i32)?;
            ops::i32_store8(vm, 0, l7, 59u32, 112i32)?;
            ops::i32_store8(vm, 0, l7, 60u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 61u32, 114i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8223698699648593249i64)?;
            ops::i32_store8(vm, 0, l8, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l8, 26u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l8, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 29u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, 1i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, 2i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 57i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l9, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l9, 24u32, 8026576055897257077i64)?;
                    ops::i64_store(vm, 0, l9, 32u32, 7214894624985346917i64)?;
                    ops::i64_store(vm, 0, l9, 40u32, 2891422502707028837i64)?;
                    ops::i64_store(vm, 0, l9, 48u32, 2323344074179161964i64)?;
                    ops::i32_store8(vm, 0, l9, 56u32, 108i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l10, 16u32, 7451613640428909871i64)?;
                    ops::i32_store8(vm, 0, l10, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l10, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l10, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l10, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l10, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l10, 29u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
                    let __t1 = s_i32_0;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, 3i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, 4i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 58i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 42i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 42i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l11, 16u32, 8030516718489137735i64)?;
                            ops::i64_store(vm, 0, l11, 24u32, 8026576055897257077i64)?;
                            ops::i64_store(vm, 0, l11, 32u32, 7214894624985346917i64)?;
                            ops::i64_store(vm, 0, l11, 40u32, 2891422502707028837i64)?;
                            ops::i64_store(vm, 0, l11, 48u32, 7214834966586418020i64)?;
                            ops::i32_store8(vm, 0, l11, 56u32, 99i32)?;
                            ops::i32_store8(vm, 0, l11, 57u32, 115i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
                            l12 = s_i32_1;
                            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                            ops::i32_store(vm, 0, l12, 4u32, 11i32)?;
                            ops::i32_store(vm, 0, l12, 8u32, 11i32)?;
                            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l12, 16u32, 8386105371570413609i64)?;
                            ops::i32_store8(vm, 0, l12, 24u32, 117i32)?;
                            ops::i32_store8(vm, 0, l12, 25u32, 114i32)?;
                            ops::i32_store8(vm, 0, l12, 26u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                            let __t2 = s_i32_0;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t2);
                        } else {
                        }
                    }
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, 1i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, s_i32_1, 0i32, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l14 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, 2i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, s_i32_1, 1i32, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l16 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l4, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l18 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 61i32, host)?;
            vm.deduct_1(host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 7161128523421016398i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 7161901415922868325i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 7935469422924537971i64)?;
            ops::i64_store(vm, 0, l19, 40u32, 8245933105133679727i64)?;
            ops::i64_store(vm, 0, l19, 48u32, 7306086968195293300i64)?;
            ops::i32_store8(vm, 0, l19, 56u32, 68i32)?;
            ops::i32_store8(vm, 0, l19, 57u32, 99i32)?;
            ops::i32_store8(vm, 0, l19, 58u32, 115i32)?;
            ops::i32_store8(vm, 0, l19, 59u32, 68i32)?;
            ops::i32_store8(vm, 0, l19, 60u32, 99i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7286934622324156020i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 8314564539323474798i64)?;
            ops::i32_store8(vm, 0, l20, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l20, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l20, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l20, 35u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, l20, host)?;
            let __t3 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, s_i32_1, 1i32, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
    l22 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
    }

    #[inline(never)]
    pub fn f_41fd7b3d6641(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_41fd7b3d6641_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f6b96251c404(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_gt_u(l1, 2147417856i64) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l2 = ops::i32_wrap_i64(l1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(16i32, l2), host)?;
    l3 = s_i32_0;
    l4 = ops::i32_add(l3, 16i32);
    'blk_2: {
        if ops::i32_gt_u(l2, 0i32) != 0 {
            vm.memory_fill(0, l4, ops::i32_and(l0, 255i32), l2, host)?;
        }
    }
    ops::i32_store(vm, 0, l3, 0u32, l4)?;
    ops::i32_store(vm, 0, l3, 4u32, l2)?;
    ops::i32_store(vm, 0, l3, 8u32, l2)?;
    ops::i32_store(vm, 0, l3, 12u32, 0i32)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_9430e5b9e1d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1024i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 1024i64)) != 0 {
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
    pub fn f_20391cc05a5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1024i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 1024i64)) != 0 {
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
    pub fn f_c8ec6ff78b3e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = ops::i64_and(s_i64_0, 1023i64);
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
    pub fn f_18e628fbabc1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l4 = ops::i64_and(s_i64_0, 1023i64);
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 1024i64, host)?;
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
    pub fn f_a88f86a3231d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l3 = ops::i64_and(l1, 1023i64);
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
    pub fn f_5b05533d9ad6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l4 = ops::i64_and(l1, 1023i64);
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 1024i64, host)?;
    l11 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l11, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 8usize, l11, l4, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l11, host)?;
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_867f8b289a45_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = 1i32;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 1usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_867f8b289a45(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_867f8b289a45_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8d646ffdc285(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l40 = ops::i64_and(s_i64_0, 1023i64);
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
                        let __call_res = Self::f_8d646ffdc285(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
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
                        let __call_res = Self::f_8d646ffdc285(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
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
                    let __call_res = Self::f_8d646ffdc285(vm, dispatch, g_map, c_map, l24, s_i32_1, host);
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
                                    let __call_res = Self::f_8d646ffdc285(vm, dispatch, g_map, c_map, l24, l82, host);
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
    pub fn f_b758a3c55daf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = ops::i64_and(s_i64_0, 1023i64);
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
    pub fn f_114257b9a9f9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l4 = ops::i64_and(s_i64_0, 1023i64);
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 1024i64, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l17, l0, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l12, host)?;
    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l17, l4, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l17, host)?;
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_482460e9a704(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 1024i64, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, 1024i64)) != 0 {
                break 'blk_2;
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l4, 0i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l6 = s_i32_0;
    l7 = l1;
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
                s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                l12 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l0, l12, host)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 0i32, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l12, host)?;
                        l14 = ops::i64_and(s_i64_0, 1023i64);
                        s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l4, l14, host)?;
                        s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_2, 1i64, host)?;
                        dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l4, l14, s_i64_2, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                        l15 = s_i32_0;
                        l16 = l12;
                        l17 = 1i32;
                        l18 = l15;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store(vm, 0, l19, 0u32, l16)?;
                        ops::i32_store8(vm, 0, l19, 4u32, l17)?;
                        ops::i32_store(vm, 0, l19, 8u32, l18)?;
                        l20 = l19;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l6, l20, host)?;
                    } else {
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l6, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    'blk_8: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l22 = l0;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 1024i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 1024i64, host)?;
    l24 = s_i32_0;
    l25 = 0i64;
    l26 = 0i64;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l26, 1024i64)) != 0 {
                break 'blk_9;
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l23, l25, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l24, l25, host)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l4, l26, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l25, s_i64_1, host)?;
            l25 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l26, 1i64, host)?;
            l26 = s_i64_0;
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l27 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l27, l21, host)?;
    l28 = l21;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_11;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_13: {
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                l33 = ops::i64_and(s_i64_0, 1023i64);
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l24, l33, host)?;
                l34 = s_i64_0;
                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l27, l34, l32, host)?;
                s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l34, 1i64, host)?;
                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 9usize, l24, l33, s_i64_2, host)?;
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l27, host)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 1024i64, host)?;
    l36 = s_i32_0;
    l37 = 0i64;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l37, 1024i64)) != 0 {
                break 'blk_14;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l4, l37, host)?;
            l38 = s_i64_0;
            'blk_16: {
                if ops::i64_eq(l38, 0i64) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l3, l37, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l3, l37, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), l38, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
                    l40 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l40, l39, host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l23, l37, host)?;
                    l41 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l41, l38, host)?;
                    l42 = s_i64_0;
                    'blk_17: {
                        'blk_18: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l41, l42)) != 0 {
                                break 'blk_17;
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l35, l41, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l40, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l41, 1i64, host)?;
                            l41 = s_i64_0;
                            continue 'blk_18;
                            break 'blk_18;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l36, s_i32_1, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l37, 1i64, host)?;
            l37 = s_i64_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    l43 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l36, host)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 40i32, host)?;
    l45 = s_i32_0;
    vm.memory_copy(0, 0, l45, l43, 40i32, host)?;
    ops::i32_store(vm, 0, l45, 24u32, l44)?;
    l46 = l45;
    return Ok(l46);
    }

    #[inline(never)]
    pub fn f_d5f224235749_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            return dispatch.tail_step_p_unit_ret_i32(c_map, 1usize);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1024i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, 1024i64)) != 0 {
                break 'blk_2;
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 3usize, l1, 0i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
            l2 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
                l8 = ops::i64_and(s_i64_0, 1023i64);
                s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l1, l8, host)?;
                s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, s_i64_2, 1i64, host)?;
                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, l1, l8, s_i64_2, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1024i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 1024i64, host)?;
    l10 = s_i32_0;
    l11 = 0i64;
    l12 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l12, 1024i64)) != 0 {
                break 'blk_7;
            }
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 3usize, l9, l11, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 3usize, l10, l11, host)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l1, l12, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, s_i64_1, host)?;
            l11 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l12, 1i64, host)?;
            l12 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l13 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, l0, host)?;
    l14 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_11: {
                s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
                l19 = ops::i64_and(s_i64_0, 1023i64);
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l10, l19, host)?;
                l20 = s_i64_0;
                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 10usize, l13, l20, l18, host)?;
                s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l20, 1i64, host)?;
                dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 7usize, l10, l19, s_i64_2, host)?;
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l13, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 1024i64, host)?;
    l24 = s_i32_0;
    l25 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l25, 1024i64)) != 0 {
                break 'blk_12;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l1, l25, host)?;
            l26 = s_i64_0;
            'blk_14: {
                if ops::i64_eq(l26, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l24, l23, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l26, host)?;
                    l27 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l9, l25, host)?;
                    l28 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l28, l26, host)?;
                    l29 = s_i64_0;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l28, l29)) != 0 {
                                break 'blk_15;
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l21, l28, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l27, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l28, 1i64, host)?;
                            l28 = s_i64_0;
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l27, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l24, s_i32_1, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 1i64, host)?;
            l25 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l24, host)?;
    l30 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
    }

    #[inline(never)]
    pub fn f_d5f224235749(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d5f224235749_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8182a23cf1f9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l66: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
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
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l7, l11, 0i32, host)?;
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
                                l26 = l25;
                                l27 = l23;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store(vm, 0, l28, 0u32, l26)?;
                                ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                l29 = l28;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l8, l29, host)?;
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
    l30 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 16u32, l30)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l7, l31, 0i32, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = l7;
            l34 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l33)?;
            ops::i32_store8(vm, 0, l36, 4u32, l34)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
    l40 = s_i32_0;
    l41 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l41, l40) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
            l42 = s_i32_0;
            'blk_12: {
                s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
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
                        s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                        l45 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l43, l45, host)?;
                        'blk_16: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l46 = l45;
                                l47 = l43;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l48 = s_i32_0;
                                ops::i32_store(vm, 0, l48, 0u32, l46)?;
                                ops::i32_store(vm, 0, l48, 4u32, l47)?;
                                l49 = l48;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, l49, host)?;
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l41 = ops::i32_add(l41, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l50 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    l51 = s_i32_0;
    l52 = l7;
    l53 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l54 = s_i32_0;
    vm.memory_copy(0, 0, l54, l52, 40i32, host)?;
    ops::i32_store8(vm, 0, l54, 28u32, l53)?;
    l55 = l54;
    l56 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l57 = s_i32_0;
    vm.memory_copy(0, 0, l57, l55, 40i32, host)?;
    ops::i32_store(vm, 0, l57, 32u32, l56)?;
    l58 = l57;
    l59 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
    l60 = s_i32_0;
    vm.memory_copy(0, 0, l60, l58, 40i32, host)?;
    ops::i32_store(vm, 0, l60, 36u32, l59)?;
    l7 = l60;
    l61 = l7;
    l62 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l61)?;
    ops::i32_store8(vm, 0, l65, 4u32, l62)?;
    ops::i32_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_69b0007cd635(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1024i64;
    l4 = l0;
    l5 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 2usize, l4, l5, l6, l3, l1, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l10 = s_i32_0;
            'blk_4: {
                if l2 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, l10, host)?;
                    l4 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l11 = ops::i64_extend_i32_u(s_i32_0);
            'blk_5: {
                if ops::i64_eq(l11, 0i64) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
            'blk_6: {
                if ops::i64_lt_u(l11, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l10, s_i64_1, host)?;
            l12 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
            l6 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = l4;
    l14 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l7, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, l13)?;
    ops::i32_store8(vm, 0, l18, 4u32, l14)?;
    ops::i32_store(vm, 0, l18, 8u32, l15)?;
    ops::i32_store(vm, 0, l18, 12u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

}
