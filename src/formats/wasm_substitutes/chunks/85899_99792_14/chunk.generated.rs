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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_14`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_957e701fecf7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l5, l1, s_i32_2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l5;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store8(vm, 0, l12, 5u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_4: {
                s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                l5 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l24 = l23;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l25 = s_i32_0;
                        ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                        ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                        l26 = l25;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, l24)?;
                        ops::i32_store(vm, 0, l27, 4u32, l26)?;
                        l28 = l27;
                        vm.set_mapped_i32(g_map, 0usize, l4)?;
                        return Ok(l28);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                l29 = s_i32_0;
                l30 = 0i32;
                l32 = 0i64;
                l33 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l34 = s_i32_0;
                ops::i64_store(vm, 0, l34, 0u32, l32)?;
                ops::i64_store(vm, 0, l34, 8u32, l33)?;
                l31 = l34;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, l29, host)?;
                        l35 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l36 = l5;
                                l37 = 0i32;
                                l38 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                l39 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l40 = s_i32_0;
                                ops::i32_store(vm, 0, l40, 0u32, l36)?;
                                ops::i32_store8(vm, 0, l40, 4u32, l37)?;
                                ops::i32_store8(vm, 0, l40, 5u32, l38)?;
                                ops::i32_store(vm, 0, l40, 8u32, l39)?;
                                l41 = l40;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l42 = s_i32_0;
                                ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                                ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                                l43 = l42;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l44 = s_i32_0;
                                ops::i32_store(vm, 0, l44, 0u32, l41)?;
                                ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                l45 = l44;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l45);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l35, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l30 = 1i32;
                                s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                l46 = 1114112i64;
                                l47 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l48 = s_i32_2;
                                ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, l48, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                l31 = s_i32_0;
                            } else {
                            }
                        }
                    } else {
                        l30 = 1i32;
                        l31 = l29;
                    }
                }
                'blk_11: {
                    if l30 != 0 {
                        'blk_12: {
                            if l2 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l31, l3, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_13: {
                            if s_i32_0 != 0 {
                                l49 = l5;
                                l50 = 1i32;
                                l51 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l52 = s_i32_0;
                                ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                                ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                                l53 = l52;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store(vm, 0, l54, 0u32, l49)?;
                                ops::i32_store8(vm, 0, l54, 4u32, l50)?;
                                ops::i32_store8(vm, 0, l54, 5u32, l51)?;
                                ops::i32_store(vm, 0, l54, 8u32, l53)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                l57 = l56;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l58 = s_i32_0;
                                ops::i32_store(vm, 0, l58, 0u32, l55)?;
                                ops::i32_store(vm, 0, l58, 4u32, l57)?;
                                l59 = l58;
                                vm.set_mapped_i32(g_map, 0usize, l4)?;
                                return Ok(l59);
                            } else {
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l6, l31, host)?;
                    } else {
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l60 = l5;
    l61 = 1i32;
    l62 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l60)?;
    ops::i32_store8(vm, 0, l65, 4u32, l61)?;
    ops::i32_store8(vm, 0, l65, 5u32, l62)?;
    ops::i32_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l6, host)?;
    l67 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, l66)?;
    ops::i32_store(vm, 0, l68, 4u32, l67)?;
    l69 = l68;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l69);
    }

    #[inline(never)]
    pub fn f_48356c50e979(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l6;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store8(vm, 0, l15, 5u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l1, host)?;
        }
    }
    l21 = s_i32_0;
    l22 = l21;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_5: {
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                l27 = 1114112i64;
                l28 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l29 = s_i32_4;
                ops::i64_store(vm, 0, l29, 0u32, l27)?;
                ops::i64_store(vm, 0, l29, 8u32, l28)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, s_i32_2, 0i32, l29, 1i32, s_i32_6, host)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l31 = l6;
                        l32 = 0i32;
                        l33 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l34 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                        l35 = s_i32_0;
                        ops::i32_store(vm, 0, l35, 0u32, l31)?;
                        ops::i32_store8(vm, 0, l35, 4u32, l32)?;
                        ops::i32_store8(vm, 0, l35, 5u32, l33)?;
                        ops::i32_store(vm, 0, l35, 8u32, l34)?;
                        l36 = l35;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                        ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                        l38 = l37;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, l36)?;
                        ops::i32_store(vm, 0, l39, 4u32, l38)?;
                        l40 = l39;
                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                        return Ok(l40);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                l41 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l46, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l6, l46, host)?;
                            l47 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l48 = l6;
                                    l49 = 0i32;
                                    l50 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store(vm, 0, l52, 0u32, l48)?;
                                    ops::i32_store8(vm, 0, l52, 4u32, l49)?;
                                    ops::i32_store8(vm, 0, l52, 5u32, l50)?;
                                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                                    l53 = l52;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l54 = s_i32_0;
                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                    l55 = l54;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l53)?;
                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                    l57 = l56;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                            l59 = 1114112i64;
                                            l60 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l61 = s_i32_2;
                                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l58, 0i64, l61, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l62 = 1114112i64;
                                                    l63 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l64 = s_i32_2;
                                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l58, 2i64, l64, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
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
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l6, l46, host)?;
                            l65 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
                            'blk_16: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l66 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                    l68 = l67;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store(vm, 0, l69, 0u32, l66)?;
                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                    l70 = l69;
                                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                                    return Ok(l70);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 5u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l71 = 1114112i64;
                                    l72 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l73 = s_i32_2;
                                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l58, 1i64, l73, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                    l74 = s_i32_0;
                                    'blk_18: {
                                        if l3 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l74, l4, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l75 = l6;
                                            l76 = 1i32;
                                            l77 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l78 = s_i32_0;
                                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                            l79 = l78;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l80 = s_i32_0;
                                            ops::i32_store(vm, 0, l80, 0u32, l75)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store8(vm, 0, l80, 4u32, l76)?;
                                            ops::i32_store8(vm, 0, l80, 5u32, l77)?;
                                            ops::i32_store(vm, 0, l80, 8u32, l79)?;
                                            l81 = l80;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l82 = s_i32_0;
                                            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                            l83 = l82;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l84 = s_i32_0;
                                            ops::i32_store(vm, 0, l84, 0u32, l81)?;
                                            ops::i32_store(vm, 0, l84, 4u32, l83)?;
                                            l85 = l84;
                                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                                            return Ok(l85);
                                        } else {
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, l74, host)?;
                                } else {
                                }
                            }
                        }
                        l44 = ops::i32_add(l44, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l86 = l6;
    l87 = 1i32;
    l88 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
    l90 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, l86)?;
    ops::i32_store8(vm, 0, l91, 4u32, l87)?;
    ops::i32_store8(vm, 0, l91, 5u32, l88)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l7, host)?;
    l93 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i32_store(vm, 0, l94, 4u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_3e091db512a5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l4;
            l7 = 2i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 4u32, l7)?;
            ops::i32_store8(vm, 0, l12, 5u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l4;
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l14)?;
            ops::i32_store8(vm, 0, l21, 4u32, l15)?;
            ops::i32_store8(vm, 0, l21, 5u32, l16)?;
            ops::i32_store(vm, 0, l21, 8u32, l18)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = l4;
            l25 = 1i32;
            l26 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            l29 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l24)?;
            ops::i32_store8(vm, 0, l30, 4u32, l25)?;
            ops::i32_store8(vm, 0, l30, 5u32, l26)?;
            ops::i32_store(vm, 0, l30, 8u32, l28)?;
            ops::i32_store(vm, 0, l30, 12u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = l4;
            l34 = 2i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l36, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l36, 32u32, 8079569213543292985i64)?;
            ops::i32_store8(vm, 0, l36, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l36, 41u32, 121i32)?;
            ops::i32_store8(vm, 0, l36, 42u32, 108i32)?;
            ops::i32_store8(vm, 0, l36, 43u32, 111i32)?;
            ops::i32_store8(vm, 0, l36, 44u32, 97i32)?;
            ops::i32_store8(vm, 0, l36, 45u32, 100i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l36, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l33)?;
            ops::i32_store8(vm, 0, l40, 4u32, l34)?;
            ops::i32_store8(vm, 0, l40, 5u32, l35)?;
            ops::i32_store(vm, 0, l40, 8u32, l37)?;
            ops::i32_store(vm, 0, l40, 12u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l41);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l42, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l43 = l4;
            l44 = 1i32;
            l45 = 0i32;
            l46 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l43)?;
            ops::i32_store8(vm, 0, l49, 4u32, l44)?;
            ops::i32_store8(vm, 0, l49, 5u32, l45)?;
            ops::i32_store(vm, 0, l49, 8u32, l46)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 12u32, l48)?;
            l50 = l49;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l50);
        } else {
        }
    }
    l51 = l1;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l52 = s_i32_2;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l52, 16u32, l51)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l42, l52, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l54 = l4;
            l55 = 2i32;
            l56 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l57 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l54)?;
            ops::i32_store8(vm, 0, l60, 4u32, l55)?;
            ops::i32_store8(vm, 0, l60, 5u32, l56)?;
            ops::i32_store(vm, 0, l60, 8u32, l57)?;
            ops::i32_store(vm, 0, l60, 12u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l61);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l62 = l4;
            l63 = 0i32;
            vm.deduct_1(host)?;
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l62)?;
            ops::i32_store8(vm, 0, l69, 4u32, l63)?;
            ops::i32_store8(vm, 0, l69, 5u32, l64)?;
            ops::i32_store(vm, 0, l69, 8u32, l66)?;
            ops::i32_store(vm, 0, l69, 12u32, l68)?;
            l70 = l69;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l70);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
    l71 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l71, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l72 = l4;
            l73 = 0i32;
            l74 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l72)?;
            ops::i32_store8(vm, 0, l79, 4u32, l73)?;
            ops::i32_store8(vm, 0, l79, 5u32, l74)?;
            ops::i32_store(vm, 0, l79, 8u32, l76)?;
            ops::i32_store(vm, 0, l79, 12u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l71, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l71, host)?;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l81 = l4;
            l82 = 1i32;
            l83 = 0i32;
            l84 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l81)?;
            ops::i32_store8(vm, 0, l87, 4u32, l82)?;
            ops::i32_store8(vm, 0, l87, 5u32, l83)?;
            ops::i32_store(vm, 0, l87, 8u32, l84)?;
            ops::i32_store(vm, 0, l87, 12u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l88);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l89 = 1114112i64;
            l90 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l91 = s_i32_2;
            ops::i64_store(vm, 0, l91, 0u32, l89)?;
            ops::i64_store(vm, 0, l91, 8u32, l90)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l71, 0i64, l91, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l92 = 1114112i64;
            l93 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l94 = s_i32_2;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l71, 0i64, l94, host)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l4, l95, l2, host)?;
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l97 = l96;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l97);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l98 = l4;
                    l99 = 1i32;
                    l100 = 0i32;
                    l101 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l104, 4u32, l99)?;
                    ops::i32_store8(vm, 0, l104, 5u32, l100)?;
                    ops::i32_store(vm, 0, l104, 8u32, l101)?;
                    ops::i32_store(vm, 0, l104, 12u32, l103)?;
                    l105 = l104;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l105);
                } else {
                }
            }
        } else {
        }
    }
    l106 = l4;
    l107 = 0i32;
    l108 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l109 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    l112 = l111;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, l106)?;
    ops::i32_store8(vm, 0, l113, 4u32, l107)?;
    ops::i32_store8(vm, 0, l113, 5u32, l108)?;
    ops::i32_store(vm, 0, l113, 8u32, l110)?;
    ops::i32_store(vm, 0, l113, 12u32, l112)?;
    l114 = l113;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l114);
    }

    #[inline(never)]
    pub fn f_c7eee432aeaa_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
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
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 4708267568373264999i64)?;
            ops::i32_store8(vm, 0, l9, 40u32, 83i32)?;
            ops::i32_store8(vm, 0, l9, 41u32, 77i32)?;
            ops::i32_store8(vm, 0, l9, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 45u32, 100i32)?;
            ops::i32_store8(vm, 0, l9, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l13, l2, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l15 = l13;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = l13;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 4708267568373264967i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 2334382411613228371i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7598543892943762281i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 7955925892589447022i64)?;
            ops::i32_store8(vm, 0, l22, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l22, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l22, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l22, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l22, 52u32, 118i32)?;
            ops::i32_store8(vm, 0, l22, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l20)?;
            ops::i32_store8(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_2;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l26, 0i64, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    l30 = 1114112i64;
                    l31 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_2;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l26, 1i64, l32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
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
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l34 = l35;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l36 = s_i32_0;
    l37 = l5;
    'blk_6: {
        if l33 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l38 = l13;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l40, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l40, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l40, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l40, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l40, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l41 = s_i32_1;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l41, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l41, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l41, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l41, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l41, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l41, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l41, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l41, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l40, l41, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l43, 4u32, l39)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l13, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l46 = l13;
                    l47 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l51 = l13;
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l54, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l54, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l54, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l54, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l54, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l53, l54, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l55 = s_i32_1;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 8i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l55, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l55, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l55, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l57, 4u32, l52)?;
                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l34 = s_i32_0;
        } else {
            l59 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l60 = s_i32_2;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l60, 16u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l13, l26, l60, host)?;
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l62 = l13;
                    l63 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l65, 4u32, l63)?;
                    ops::i32_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l66));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
            l34 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l34, l3, host)?;
    l67 = s_i32_0;
    l68 = l13;
    l69 = l67;
    l70 = l3;
    l71 = l36;
    l72 = l37;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    let __t0 = l68;
    let __t1 = l69;
    let __t2 = l70;
    let __t3 = l71;
    let __t4 = l72;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_c7eee432aeaa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c7eee432aeaa_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_db47d4307cfd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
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
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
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
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l4 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 53u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l13, host)?;
    l14 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, l14, s_i32_2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = l3;
            l17 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store8(vm, 0, l19, 4u32, l17)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = l3;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l23, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l23, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l23, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l23, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l24, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l24, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l24, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l24, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l24, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l24, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l23, l24, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l21)?;
            ops::i32_store8(vm, 0, l26, 4u32, l22)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l27);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
    l4 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l28 = l3;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l30, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l30, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l30, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l30, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l30, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l30, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l31, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l31, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l31, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l31, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l31, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l31, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l31, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l28)?;
            ops::i32_store8(vm, 0, l33, 4u32, l29)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l34);
        } else {
        }
    }
    l35 = 0i32;
    l36 = 1114112i64;
    l37 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l38 = s_i32_2;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l38, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l35 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
            l4 = s_i64_0;
        } else {
        }
    }
    l39 = l1;
    l40 = l4;
    l41 = 1114112i64;
    l42 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_2;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l43, host)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l44, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, s_i32_1, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l46 = l3;
                    l47 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l47)?;
                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l50);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l39 = s_i32_0;
                    l40 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l39, l40, host)?;
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l40, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l53, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
            l54 = s_i32_0;
            l55 = l3;
            l56 = 0i32;
            l57 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l55)?;
            ops::i32_store8(vm, 0, l58, 4u32, l56)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l59);
        }
    }
    l51 = s_i32_0;
    'blk_12: {
        if l35 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l60 = 1114112i64;
                    l61 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_2;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l4, l62, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l63 = l3;
                    l64 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l65, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l65, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l66, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l66, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l66, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l66, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l66, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l65, l66, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l67 = s_i32_1;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l67, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l67, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l67, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l67, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l67, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l67, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l67, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l67, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l67, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l67, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l67, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l63)?;
                    ops::i32_store8(vm, 0, l69, 4u32, l64)?;
                    ops::i32_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l70);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
            l4 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    vm.deduct_1(host)?;
    'blk_15: {
        if ops::i64_ne(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l71 = l3;
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l73, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l73, 40u32, 8243122676036563822i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l74, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l74, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l74, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l74, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l74, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l74, 28u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l75 = s_i32_1;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l75, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l75, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l75, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l75, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l75, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l75, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, l71)?;
            ops::i32_store8(vm, 0, l77, 4u32, l72)?;
            ops::i32_store(vm, 0, l77, 8u32, l76)?;
            l78 = l77;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l78);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l79 = 1114112i64;
            l80 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l81 = s_i32_2;
            ops::i64_store(vm, 0, l81, 0u32, l79)?;
            ops::i64_store(vm, 0, l81, 8u32, l80)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l51, 0i64, l81, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l82 = 1114112i64;
            l83 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l84 = s_i32_2;
            ops::i64_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l51, 0i64, l84, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l3, l85, host)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l87 = l3;
                    l88 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, l87)?;
                    ops::i32_store8(vm, 0, l90, 4u32, l88)?;
                    ops::i32_store(vm, 0, l90, 8u32, l89)?;
                    l91 = l90;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l91);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                    l92 = s_i32_0;
                    l93 = 1114112i64;
                    l94 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l95 = s_i32_2;
                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l92, 0i64, l95, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l96 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                    'blk_20: {
                        if ops::i32_ge_u(l96, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l96, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            'blk_22: {
                                if ops::i32_eq(l96, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                    'blk_23: {
                                        if ops::i32_eq(l96, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                            'blk_24: {
                                                if ops::i32_eq(l96, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                    'blk_25: {
                                                        if ops::i32_eq(l96, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l96, s_i32_1);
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
                    l97 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l97) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l92, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l51 = l92;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l51, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_2;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l3, l51, l98, host)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l100 = l3;
                    l101 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                    vm.deduct_1(host)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l100)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l101)?;
                    ops::i32_store(vm, 0, l103, 8u32, l102)?;
                    l104 = l103;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
            l51 = s_i32_0;
        } else {
        }
    }
    l105 = l3;
    vm.deduct_1(host)?;
    l106 = 1i32;
    l107 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, l105)?;
    ops::i32_store8(vm, 0, l108, 4u32, l106)?;
    ops::i32_store(vm, 0, l108, 8u32, l107)?;
    l109 = l108;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l109);
    }

    #[inline(never)]
    pub fn f_986609c202b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 7165055622724282226i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l8, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l8, 28u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l9, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l9, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l9, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l4, 0i64, l15, host)?;
    l16 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, s_i32_1, host)?;
    l17 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l17) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
            l18 = 8589934592i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l20, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, l16, s_i32_2, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = l3;
                    l23 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l25, 4u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
            l17 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l17) != 0 {
            l27 = l3;
            l28 = 1i32;
            l29 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l27)?;
            ops::i32_store8(vm, 0, l30, 4u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            vm.deduct_1(host)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l32 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l32, s_i32_1, host)?;
    l33 = l4;
    l34 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l35 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l34, l35) != 0 {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
            s_i32_0 = ops::i64_le_u(l35, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l36 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l33, l34, l35, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l36)?;
            ops::i32_store(vm, 0, l38, 4u32, l37)?;
            s_i32_0 = l38;
        } else {
            vm.deduct_1(host)?;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l39)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            s_i32_0 = l42;
        }
    }
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
            l44 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l32, l44, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l32, host)?;
    l45 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l45, 0i64, host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l47 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l3, s_i32_1, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l49 = l3;
                    l50 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l52, 4u32, l50)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l53);
                } else {
                }
            }
            l54 = l4;
            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
            l55 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l56 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l55, l56) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l54, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l56, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l57 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l54, l55, l56, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                    s_i32_0 = l59;
                } else {
                    l60 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                    s_i32_0 = l63;
                }
            }
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l65, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    s_i32_0 = l66;
                }
            }
            l4 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l67 = l3;
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l69, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l69, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l69, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l69, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l69, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l69, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l70 = s_i32_1;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l70, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l70, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l70, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l70, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l70, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l69, l70, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l71, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l71, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l71, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l71, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, l67)?;
                    ops::i32_store8(vm, 0, l73, 4u32, l68)?;
                    ops::i32_store(vm, 0, l73, 8u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l74);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l46, 8u32)?;
                    l75 = s_i32_0;
                    l76 = l3;
                    l77 = 0i32;
                    l78 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, l76)?;
                    ops::i32_store8(vm, 0, l79, 4u32, l77)?;
                    ops::i32_store(vm, 0, l79, 8u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l80);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l81 = l3;
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l83, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l84, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l84, 25u32, 115i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l84, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l84, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l84, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l83, l84, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l85 = s_i32_1;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l85, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l85, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l86 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l81)?;
            ops::i32_store8(vm, 0, l87, 4u32, l82)?;
            ops::i32_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l88);
        } else {
        }
    }
    l89 = l3;
    l90 = 1i32;
    l91 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, l89)?;
    ops::i32_store8(vm, 0, l92, 4u32, l90)?;
    ops::i32_store(vm, 0, l92, 8u32, l91)?;
    l93 = l92;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l93);
    }

    #[inline(never)]
    pub fn f_b60e117eea78(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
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
            vm.set_mapped_i32(g_map, 0usize, l2)?;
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
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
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
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l25 = l4;
                                        l26 = 1i32;
                                        l27 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l28 = s_i32_0;
                                        ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                        ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                        l29 = l28;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l30 = s_i32_0;
                                        ops::i32_store(vm, 0, l30, 0u32, l25)?;
                                        ops::i32_store8(vm, 0, l30, 4u32, l26)?;
                                        ops::i32_store8(vm, 0, l30, 5u32, l27)?;
                                        ops::i32_store(vm, 0, l30, 8u32, l29)?;
                                        l31 = l30;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l31);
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
    l32 = l4;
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
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_47f9e928eea8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 32i64;
            l5 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_1;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 126i64;
                    l8 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l9 = s_i32_1;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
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
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l16);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l17 = l0;
                    l18 = 1i32;
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l17)?;
                    ops::i32_store8(vm, 0, l22, 4u32, l18)?;
                    ops::i32_store8(vm, 0, l22, 5u32, l19)?;
                    ops::i32_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l23);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
    l24 = 1114112i64;
    l25 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_6;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, 1i32, s_i32_2, 1i32, l1, 0i32, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l29 = l28;
            l30 = 0i32;
            l31 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l29)?;
            ops::i32_store8(vm, 0, l33, 4u32, l30)?;
            ops::i32_store8(vm, 0, l33, 5u32, l31)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l34);
        } else {
        }
    }
    l35 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
    l38 = s_i32_0;
    l39 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l39, l38) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l37, ops::i32_mul(l39, 4i32)), 0u32)?;
            l40 = s_i32_0;
            'blk_8: {
                s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l41 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l41, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l28, l41, s_i32_2, 1i32, host)?;
                        l42 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                        l28 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l43 = l42;
                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                return Ok(l43);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 5u32)?;
                        l44 = s_i32_0;
                        'blk_11: {
                            if ops::i32_eqz(l44) != 0 {
                                s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l28, l41, s_i32_2, 1i32, host)?;
                                l45 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                l28 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                'blk_12: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l46 = l45;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l46);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l45, 5u32)?;
                                l44 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_13: {
                            if l44 != 0 {
                                l35 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l41, host)?;
                                l47 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                                l28 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l47, 5u32)?;
                                    }
                                }
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l48 = l47;
                                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                                        return Ok(l48);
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
            l39 = ops::i32_add(l39, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l49 = l28;
    l50 = 1i32;
    l51 = ops::i32_eqz(l35);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l53 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, l49)?;
    ops::i32_store8(vm, 0, l54, 4u32, l50)?;
    ops::i32_store8(vm, 0, l54, 5u32, l51)?;
    ops::i32_store(vm, 0, l54, 8u32, l53)?;
    l55 = l54;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_fed7705fc428(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, s_i32_1, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_f1ab65b25ae3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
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
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(ops::i64_add(l4, 1i64), l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l8 = 1114112i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l10, host)?;
                    l11 = 2228453i64;
                    l12 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_1;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l14)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l19);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 2i64), host)?;
    l4 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = 1114112i64;
            l21 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_2;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l22, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l23)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l28);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
    l4 = s_i64_0;
    'blk_6: {
        if ops::i64_lt_u(ops::i64_add(l4, 1i64), l3) != 0 {
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_2;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l31, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l32 = 1114112i64;
                    l33 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_2;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l34, host)?;
                    l35 = 2228452i64;
                    l36 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_1;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l37, host)?;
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
            vm.deduct_1(host)?;
            l4 = ops::i64_add(l4, 2i64);
            'blk_9: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    l38 = 1114112i64;
                    l39 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_2;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l40, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    vm.deduct_1(host)?;
    l41 = s_i32_0;
    l42 = 0i32;
    l43 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l42)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l4, l3) != 0 {
                    l43 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l44 = 1114112i64;
            l45 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_2;
            ops::i64_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l46, host)?;
            l47 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, s_i32_1, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    l42 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l47, s_i32_1, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                } else {
                }
            }
            'blk_16: {
                if ops::i64_ge_u(ops::i64_add(l4, 1i64), l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l48 = 1114112i64;
                    l49 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_2;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l50, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l51 = 1114112i64;
                            l52 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l53 = s_i32_2;
                            ops::i64_store(vm, 0, l53, 0u32, l51)?;
                            ops::i64_store(vm, 0, l53, 8u32, l52)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), l53, host)?;
                            l54 = 2228452i64;
                            l55 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l56 = s_i32_1;
                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l56, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l43 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l4, 2i64), host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    l43 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l57, 16u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l58 = s_i64_0;
            'blk_21: {
                if ops::i64_ge_u(l58, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l59 = 1114112i64;
                    l60 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_2;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l58, l61, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    l43 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l65 = s_i32_0;
            l66 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l66, l65) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                    l67 = s_i32_0;
                    'blk_25: {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l67, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        l68 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                        'blk_26: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l68, 1u32)?;
                                l69 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l62, l69, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l68, 2u32)?;
                                l70 = s_i32_0;
                            }
                        }
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l62, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l41, s_i32_1, host)?;
            l4 = ops::i64_add(l58, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l41, host)?;
    l71 = s_i32_0;
    'blk_27: {
        if l43 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            l75 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l72)?;
            ops::i32_store(vm, 0, l76, 4u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l77);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
    l4 = s_i64_0;
    'blk_29: {
        if ops::i64_ge_u(l4, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l78 = 1114112i64;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l80, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l81)?;
            ops::i32_store(vm, 0, l85, 4u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l86);
        } else {
        }
    }
    l87 = 1i32;
    l88 = l71;
    l89 = ops::i64_add(l4, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store8(vm, 0, l90, 0u32, l87)?;
    ops::i32_store(vm, 0, l90, 4u32, l88)?;
    ops::i64_store(vm, 0, l90, 8u32, l89)?;
    l91 = l90;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l91);
    }

    #[inline(never)]
    pub fn f_b0fee635a509(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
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
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    l6 = 2228453i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, l8, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
            l9 = 2228452i64;
            l10 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, l11, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
        } else {
        }
    }
    l12 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i64_gt_u(l12, 0i64) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
            l13 = 2228452i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, l15, host)?;
            l16 = l0;
            l17 = l12;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l17, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                } else {
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            l29 = l1;
            l30 = l12;
            s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l31 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    s_i32_0 = l33;
                } else {
                    l34 = 0i32;
                    l35 = 0i64;
                    l36 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l34)?;
                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                    s_i32_0 = l39;
                }
            }
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                } else {
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 1i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l46 = 0i64;
                    l47 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_1;
                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l45, l48, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l45, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 2i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l49 = 0i64;
                            l50 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l51 = s_i32_1;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l45, l51, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l45, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l28, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_1, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l5, s_i32_1, host)?;
                        }
                    }
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
            l12 = ops::i64_add(l12, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l5, host)?;
    l52 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_7dc8332cc6f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    l6 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l10, host)?;
                l11 = s_i32_0;
                s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l11, host)?;
                l12 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l12, host)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l14 = l13;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l14);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l11, host)?;
                l15 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l16 = l15;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l16);
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l15, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l17 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l19 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l21 = l22;
    l23 = 0i32;
    l24 = 1i32;
    l25 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 19i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, l23)?;
    ops::i32_store8(vm, 0, l26, 17u32, l24)?;
    ops::i32_store8(vm, 0, l26, 18u32, l25)?;
    l27 = l26;
    l28 = l27;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 1i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_8: {
                l33 = l18;
                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                l34 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                l35 = s_i32_0;
                l36 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l36, l35) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l34, ops::i32_mul(l36, 4i32)), 0u32)?;
                        l37 = s_i32_0;
                        'blk_11: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l37, 1i32, l32, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l38, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l40 = l39;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l40);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                            l43 = s_i32_0;
                            l44 = 0i32;
                            'blk_13: {
                                'blk_14: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l44, l43) != 0 {
                                        break 'blk_13;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 4i32)), 0u32)?;
                                    l45 = s_i32_0;
                                    'blk_15: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l21, l45, host)?;
                                        l21 = s_i32_0;
                                    }
                                    l44 = ops::i32_add(l44, 1i32);
                                    continue 'blk_14;
                                    break 'blk_14;
                                }
                            }
                        }
                        l36 = ops::i32_add(l36, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                l46 = l20;
                s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                l47 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                l48 = s_i32_0;
                l49 = 0i32;
                'blk_16: {
                    'blk_17: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l49, l48) != 0 {
                            break 'blk_16;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                        l50 = s_i32_0;
                        'blk_18: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l50, 2i32, l32, host)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            'blk_19: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l53 = l52;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l53);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                            l54 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                            l55 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                            l56 = s_i32_0;
                            l57 = 0i32;
                            'blk_20: {
                                'blk_21: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l57, l56) != 0 {
                                        break 'blk_20;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l55, ops::i32_mul(l57, 4i32)), 0u32)?;
                                    l58 = s_i32_0;
                                    'blk_22: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l21, l58, host)?;
                                        l21 = s_i32_0;
                                    }
                                    l57 = ops::i32_add(l57, 1i32);
                                    continue 'blk_21;
                                    break 'blk_21;
                                }
                            }
                        }
                        l49 = ops::i32_add(l49, 1i32);
                        continue 'blk_17;
                        break 'blk_17;
                    }
                }
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                l59 = s_i32_1;
                ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l59, 0i32, l32, host)?;
                l60 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l60, host)?;
                l61 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
                'blk_23: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l62 = l61;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l62);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                l63 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                l64 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                l65 = s_i32_0;
                l66 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l66, l65) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                        l67 = s_i32_0;
                        'blk_26: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l21, l67, host)?;
                            l21 = s_i32_0;
                        }
                        l66 = ops::i32_add(l66, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l68 = l3;
    l69 = 1i32;
    l70 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, l68)?;
    ops::i32_store8(vm, 0, l73, 4u32, l69)?;
    ops::i32_store(vm, 0, l73, 8u32, l70)?;
    ops::i32_store(vm, 0, l73, 12u32, l72)?;
    l74 = l73;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_19257c96bc35(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l4)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    l14 = 1114112i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l16, host)?;
    l17 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l18, l3) != 0 {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l19)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l28);
                } else {
                }
            }
            l29 = 1i32;
            l30 = 1114112i64;
            l31 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_2;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l18, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l33 = s_i32_0;
            l34 = ops::i64_add(l18, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l29)?;
            ops::i32_store(vm, 0, l37, 4u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = ops::i64_add(l1, 1i64);
            'blk_5: {
                if ops::i64_ge_u(l39, l3) != 0 {
                    l40 = 0i32;
                    l41 = 0i64;
                    l42 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    l45 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store8(vm, 0, l48, 0u32, l40)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    l49 = l48;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l49);
                } else {
                }
            }
            l50 = 1114112i64;
            l51 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_2;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l39, l52, host)?;
            vm.deduct_1(host)?;
            l53 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l53, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l54 = ops::i64_add(l1, 2i64);
                    'blk_7: {
                        if ops::i64_ge_u(l54, l3) != 0 {
                            l55 = 0i32;
                            l56 = 0i64;
                            l57 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i64_store(vm, 0, l58, 0u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l55)?;
                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
                            l64 = l63;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l64);
                        } else {
                        }
                    }
                    l65 = 1i32;
                    l66 = 1114112i64;
                    l67 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_2;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l54, l68, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l69 = s_i32_0;
                    l70 = ops::i64_add(l54, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l65)?;
                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                    l74 = l73;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l74);
                } else {
                }
            }
            l75 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l53, host)?;
            l76 = s_i32_0;
            l77 = ops::i64_add(l39, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l75)?;
            ops::i32_store(vm, 0, l80, 4u32, l79)?;
            l81 = l80;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l81);
        } else {
        }
    }
    l82 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
    l83 = s_i32_0;
    l84 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l87 = s_i32_0;
    ops::i32_store8(vm, 0, l87, 0u32, l82)?;
    ops::i32_store(vm, 0, l87, 4u32, l86)?;
    l88 = l87;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_349f57714ffe_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l5, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            l7 = 0i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l6)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    l16 = l0;
    l17 = l1;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l16;
    let __t1 = l17;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_349f57714ffe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_349f57714ffe_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d3e02b5e41f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    l5 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = ops::i64_gt_u(l5, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l4, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_6: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_7: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                                }
                            }
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l4, 1i64), s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_13: {
                        if ops::i64_lt_u(l4, l3) != 0 {
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_14: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l4, host)?;
                                    l14 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                                    l4 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l15 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                            l16 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l5 = ops::i64_sub(l5, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            l5 = ops::i64_sub(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l17 = l4;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_8774169239dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l5, l2, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l10, s_i32_1);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    'blk_9: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_11;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_13: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    'blk_15: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_16: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    'blk_17: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_18: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l5, 1i64), host)?;
                    l5 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l15 = 1114112i64;
                            l16 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l17 = s_i32_2;
                            ops::i64_store(vm, 0, l17, 0u32, l15)?;
                            ops::i64_store(vm, 0, l17, 8u32, l16)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l17, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l18 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_20: {
                                if ops::i32_eq(l18, s_i32_1) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_21: {
                                        if ops::i32_ne(l18, s_i32_1) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                            l19 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                                                    l20 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l20, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                                                    l5 = s_i64_0;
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
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_25: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_26: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_27: {
                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_28: {
                                        if ops::i32_eq(l10, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            'blk_29: {
                                                if ops::i32_eq(l10, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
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
            'blk_30: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l21 = 1114112i64;
                            l22 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_2;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                    l25 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                                    l5 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_34: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l26 = 1114112i64;
                            l27 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l28 = s_i32_2;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l28, host)?;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    l29 = l5;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, l29, host)?;
                                    l30 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_8774169239dc(vm, dispatch, g_map, c_map, l0, l29, l30, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l31 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l4, l31, host)?;
                                    l5 = l30;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l5, l2) != 0 {
                                    l32 = 1114112i64;
                                    l33 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l34 = s_i32_2;
                                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l34, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                    l35 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                            l36 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l36, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                                            l5 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l4, host)?;
    l37 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_469e3b111217(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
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
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l3, l4) != 0 {
            l5 = 0i32;
            l6 = 0i32;
            l7 = 2i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            l16 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l5)?;
            ops::i32_store8(vm, 0, l17, 1u32, l6)?;
            ops::i32_store8(vm, 0, l17, 2u32, l7)?;
            ops::i32_store(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l13)?;
            ops::i32_store(vm, 0, l17, 12u32, l15)?;
            ops::i64_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = 1114112i64;
    l20 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_2;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l21, host)?;
    l22 = s_i32_0;
    l23 = 0i32;
    l24 = 0i32;
    l25 = 2i32;
    l27 = 0i64;
    l28 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l26 = l29;
    l30 = 0i32;
    l31 = l3;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
            l23 = s_i32_0;
            l25 = 1i32;
            l32 = ops::i64_add(l3, 1i64);
            'blk_4: {
                if ops::i64_lt_u(l32, l4) != 0 {
                    l33 = 1114112i64;
                    l34 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_2;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l32, l35, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l32, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l38 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eqz(l36) != 0 {
                            l30 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l26 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                    l32 = s_i64_0;
                } else {
                    l39 = 0i32;
                    l40 = 0i32;
                    l41 = 2i32;
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    l49 = l48;
                    l50 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l51, 1u32, l40)?;
                    ops::i32_store8(vm, 0, l51, 2u32, l41)?;
                    ops::i32_store(vm, 0, l51, 4u32, l45)?;
                    ops::i32_store(vm, 0, l51, 8u32, l47)?;
                    ops::i32_store(vm, 0, l51, 12u32, l49)?;
                    ops::i64_store(vm, 0, l51, 16u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l52);
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l32, host)?;
            l32 = s_i64_0;
            'blk_7: {
                if ops::i64_ge_u(l32, l4) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l53 = 1114112i64;
                    l54 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_2;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l32, l55, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l56 = 0i32;
                    l57 = 0i32;
                    l58 = 2i32;
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    l67 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store8(vm, 0, l68, 0u32, l56)?;
                    ops::i32_store8(vm, 0, l68, 1u32, l57)?;
                    ops::i32_store8(vm, 0, l68, 2u32, l58)?;
                    ops::i32_store(vm, 0, l68, 4u32, l62)?;
                    ops::i32_store(vm, 0, l68, 8u32, l64)?;
                    ops::i32_store(vm, 0, l68, 12u32, l66)?;
                    ops::i64_store(vm, 0, l68, 16u32, l67)?;
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l69);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l32, host)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l70, 8u32)?;
            l32 = s_i64_0;
            l71 = 1i32;
            l72 = l23;
            l73 = l25;
            'blk_9: {
                if l30 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = l26;
                } else {
                    vm.deduct_1(host)?;
                    l74 = 0i64;
                    l75 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                    s_i32_0 = l76;
                }
            }
            l77 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            l82 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l83 = s_i32_0;
            ops::i32_store8(vm, 0, l83, 0u32, l71)?;
            ops::i32_store8(vm, 0, l83, 1u32, l72)?;
            ops::i32_store8(vm, 0, l83, 2u32, l73)?;
            ops::i32_store(vm, 0, l83, 4u32, l77)?;
            ops::i32_store(vm, 0, l83, 8u32, l79)?;
            ops::i32_store(vm, 0, l83, 12u32, l81)?;
            ops::i64_store(vm, 0, l83, 16u32, l82)?;
            l84 = l83;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l84);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l85 = ops::i64_add(l3, 1i64);
            'blk_15: {
                if ops::i64_lt_u(l85, l4) != 0 {
                    l86 = 1114112i64;
                    l87 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_2;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l85, l88, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l23 = 1i32;
                        } else {
                        }
                    }
                    l85 = ops::i64_add(l85, 1i64);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l85 = ops::i64_add(l85, 1i64);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l22, s_i32_1, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l25 = 0i32;
                } else {
                }
            }
            'blk_22: {
                if ops::i64_lt_u(l85, l4) != 0 {
                    l89 = 1114112i64;
                    l90 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_2;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l85, l91, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l92 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l85, host)?;
            l93 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
                    l94 = s_i32_0;
                    'blk_24: {
                        if ops::i32_eqz(l92) != 0 {
                            vm.deduct_1(host)?;
                            l30 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
                            l26 = s_i32_0;
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l94, 8u32)?;
                    l85 = s_i64_0;
                } else {
                }
            }
            l95 = 1i32;
            l96 = l23;
            l97 = l25;
            vm.deduct_1(host)?;
            'blk_25: {
                if l30 != 0 {
                    s_i32_0 = l26;
                } else {
                    l98 = 0i64;
                    l99 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                    s_i32_0 = l100;
                }
            }
            l101 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l103 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            l106 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l107 = s_i32_0;
            ops::i32_store8(vm, 0, l107, 0u32, l95)?;
            ops::i32_store8(vm, 0, l107, 1u32, l96)?;
            ops::i32_store8(vm, 0, l107, 2u32, l97)?;
            ops::i32_store(vm, 0, l107, 4u32, l101)?;
            ops::i32_store(vm, 0, l107, 8u32, l103)?;
            ops::i32_store(vm, 0, l107, 12u32, l105)?;
            ops::i64_store(vm, 0, l107, 16u32, l106)?;
            l108 = l107;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l108);
        } else {
        }
    }
    l109 = 0i32;
    l110 = 0i32;
    l111 = 2i32;
    l112 = 0i64;
    l113 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l114 = s_i32_0;
    ops::i64_store(vm, 0, l114, 0u32, l112)?;
    ops::i64_store(vm, 0, l114, 8u32, l113)?;
    l115 = l114;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    l119 = l118;
    l120 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l121 = s_i32_0;
    ops::i32_store8(vm, 0, l121, 0u32, l109)?;
    ops::i32_store8(vm, 0, l121, 1u32, l110)?;
    ops::i32_store8(vm, 0, l121, 2u32, l111)?;
    ops::i32_store(vm, 0, l121, 4u32, l115)?;
    ops::i32_store(vm, 0, l121, 8u32, l117)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l121, 12u32, l119)?;
    ops::i64_store(vm, 0, l121, 16u32, l120)?;
    l122 = l121;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l122);
    }

    #[inline(never)]
    pub fn f_531b77a780a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l4, l2, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_12;
                            }
                            l9 = 1114112i64;
                            l10 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l11 = s_i32_2;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l12 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_14: {
                                if ops::i32_eq(l12, s_i32_1) != 0 {
                                    break 'blk_12;
                                } else {
                                }
                            }
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l13 = ops::i64_add(l4, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l13, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l15 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
                            l13 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l13, host)?;
                    l16 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l16, l2) != 0 {
                            s_i64_0 = l16;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l17 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l13, l17, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l18 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l18);
                        } else {
                        }
                    }
                    l13 = l16;
                    'blk_19: {
                        if ops::i64_lt_u(l13, l2) != 0 {
                            l19 = 1114112i64;
                            l20 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l21 = s_i32_2;
                            ops::i64_store(vm, 0, l21, 0u32, l19)?;
                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l13, l21, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l13, host)?;
                            l22 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                            l13 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l13, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l13, host)?;
                            l13 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l13, l2) != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l23 = 1114112i64;
                            l24 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l25 = s_i32_2;
                            ops::i64_store(vm, 0, l25, 0u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l13, l25, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l26 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_24: {
                                if ops::i32_eq(l26, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l13, 1i64), host)?;
                                    l13 = s_i64_0;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_25: {
                                        if ops::i32_ne(l26, s_i32_1) != 0 {
                                            break 'blk_21;
                                        } else {
                                        }
                                    }
                                }
                            }
                            'blk_26: {
                                if ops::i64_ge_u(l13, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l27 = 1114112i64;
                                    l28 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l29 = s_i32_2;
                                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l13, l29, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l13 = ops::i64_add(l13, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l13, host)?;
                            l30 = s_i64_0;
                            'blk_28: {
                                if ops::i64_lt_u(l30, l2) != 0 {
                                    s_i64_0 = l30;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l31 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l13, l31, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l32 = 1i32;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l32);
                                } else {
                                }
                            }
                            l13 = l30;
                            'blk_30: {
                                if ops::i64_lt_u(l13, l2) != 0 {
                                    l33 = 1114112i64;
                                    l34 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l35 = s_i32_2;
                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l13, l35, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l13, host)?;
                                    l36 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                                    l13 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 16usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_32: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 17usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 18usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_33: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    l37 = ops::i64_add(l4, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l37, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l39, 8u32)?;
                            l37 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l37, host)?;
                    l40 = s_i64_0;
                    'blk_36: {
                        if ops::i64_lt_u(l40, l2) != 0 {
                            s_i64_0 = l40;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l41 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l37, l41, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l42 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l42);
                        } else {
                        }
                    }
                    l4 = l40;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_38: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    l43 = ops::i64_add(l4, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l43, host)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                            l45 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                            l43 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l43, host)?;
                    l46 = s_i64_0;
                    'blk_40: {
                        if ops::i64_lt_u(l46, l2) != 0 {
                            s_i64_0 = l46;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l47 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l43, l47, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l48 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l48);
                        } else {
                        }
                    }
                    l4 = l46;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_42: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 22usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 23usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l49 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_43: {
                        if ops::i64_lt_u(l49, l2) != 0 {
                            s_i64_2 = l49;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l50 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l50);
                        } else {
                        }
                    }
                    l4 = l49;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_45: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 24usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 25usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l51 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_46: {
                        if ops::i64_lt_u(l51, l2) != 0 {
                            s_i64_2 = l51;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l52 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    l4 = l51;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_48: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 26usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 27usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l53 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_49: {
                        if ops::i64_lt_u(l53, l2) != 0 {
                            s_i64_2 = l53;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_50: {
                        if s_i32_0 != 0 {
                            l54 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l54);
                        } else {
                        }
                    }
                    l4 = l53;
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l55 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_398668cfc875(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    l6 = 0i32;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_1;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l12, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            l5 = 1i32;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l7, l2, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l12, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l12, s_i32_1);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l7, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    l7 = ops::i64_add(l7, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                                break 'blk_11;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l7 = ops::i64_add(l7, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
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
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l7, s_i32_2, s_i32_3, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l12, s_i32_1) != 0 {
                    l5 = 1i32;
                    s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l7, s_i32_2, s_i32_3, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            'blk_16: {
                if ops::i32_ne(l12, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, 0i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_18: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l12, s_i32_1);
                        }
                    }
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l17 = ops::i64_add(l7, 1i64);
                            'blk_20: {
                                if ops::i64_lt_u(l17, l2) != 0 {
                                    l18 = 1114112i64;
                                    l19 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l17, l20, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l17, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                            l22 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_23: {
                                if ops::i32_eq(l12, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_24: {
                                        if ops::i32_eq(l12, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            'blk_25: {
                                                if ops::i32_eq(l12, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_eq(l12, s_i32_1);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l23 = ops::i64_add(l7, 2i64);
                                    'blk_27: {
                                        if ops::i64_lt_u(l23, l2) != 0 {
                                            l24 = 1114112i64;
                                            l25 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l26 = s_i32_2;
                                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l23, l26, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l23, host)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                                    l28 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                    'blk_30: {
                                        if ops::i32_eq(l12, s_i32_1) != 0 {
                                            l29 = ops::i64_add(l7, 3i64);
                                            'blk_31: {
                                                if ops::i64_lt_u(l29, l2) != 0 {
                                                    l30 = 1114112i64;
                                                    l31 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l32 = s_i32_2;
                                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l29, l32, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l29, host)?;
                                                    l33 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                                                    'blk_33: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                                            l34 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l34, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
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
                    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    l6 = ops::i32_eq(l12, s_i32_1);
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l11, host)?;
            l35 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            'blk_34: {
                if ops::i32_ne(l35, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l35, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                } else {
                }
            }
            l6 = 0i32;
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l4, host)?;
    l36 = s_i32_0;
    l37 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l36)?;
    ops::i32_store8(vm, 0, l38, 4u32, l37)?;
    l39 = l38;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_67ddf05de27f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    l7 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
            l7 = s_i64_0;
        } else {
            l10 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l10);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l7, host)?;
    l7 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l7, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l11 = 1114112i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l13, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l14 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l7, host)?;
    l15 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l7 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l7, host)?;
            l7 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l7, l2) != 0 {
                    break 'blk_6;
                } else {
                }
            }
            l16 = 1114112i64;
            l17 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_2;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l18, host)?;
            l19 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l7, 1i64), host)?;
                    l7 = s_i64_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l19, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                }
            }
            'blk_11: {
                if ops::i64_ge_u(l7, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l20 = 1114112i64;
                    l21 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_2;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l22, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l7, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l23 = 1114112i64;
                    l24 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_2;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l25, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l26 = l0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l7, host)?;
            l27 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
            l7 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l7, host)?;
    l7 = s_i64_0;
    'blk_15: {
        if ops::i64_ge_u(l7, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l28 = 1114112i64;
            l29 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_2;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l30, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l31 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l31);
        } else {
        }
    }
    l32 = l7;
    l33 = l32;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l33, l2) != 0 {
                    l34 = 1114112i64;
                    l35 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l36 = s_i32_2;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l33, l36, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l33, s_i32_2, s_i32_3, host)?;
            l33 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l33, host)?;
            l33 = s_i64_0;
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l2, host)?;
    l37 = s_i32_0;
    l38 = l0;
    l39 = 0i64;
    l40 = l32;
    'blk_20: {
        if ops::i64_le_u(l39, l40) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
            s_i32_0 = ops::i64_le_u(l40, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l38, l39, l40, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l41)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            s_i32_0 = l43;
        } else {
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l44)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        }
    }
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
            l49 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l37, l49, host)?;
        } else {
        }
    }
    l50 = l0;
    l51 = l33;
    l52 = l2;
    'blk_23: {
        if ops::i64_le_u(l51, l52) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
            s_i32_0 = ops::i64_le_u(l52, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l53 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l50, l51, l52, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
            ops::i32_store(vm, 0, l55, 4u32, l54)?;
            s_i32_0 = l55;
        } else {
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l56)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            s_i32_0 = l59;
        }
    }
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
            l61 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l37, l61, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l37, host)?;
    l62 = s_i32_0;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l62);
    }

    #[inline(never)]
    pub fn f_c4e6272962c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l36: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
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
    let mut l97: i64 = 0i64;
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
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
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
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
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
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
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
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i64 = 0i64;
    let mut l248: i64 = 0i64;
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
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i64 = 0i64;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i64 = 0i64;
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
    let mut l294: i64 = 0i64;
    let mut l295: i64 = 0i64;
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
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i64 = 0i64;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l6 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l6, l5) != 0 {
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            l10 = 1i32;
            l11 = 0i32;
            l12 = 0i32;
            l13 = 0i32;
            l14 = 0i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l8)?;
            ops::i32_store8(vm, 0, l34, 1u32, l9)?;
            ops::i32_store8(vm, 0, l34, 2u32, l10)?;
            ops::i32_store8(vm, 0, l34, 3u32, l11)?;
            ops::i32_store8(vm, 0, l34, 4u32, l12)?;
            ops::i32_store8(vm, 0, l34, 5u32, l13)?;
            ops::i32_store(vm, 0, l34, 8u32, l17)?;
            ops::i32_store(vm, 0, l34, 12u32, l19)?;
            ops::i32_store(vm, 0, l34, 16u32, l21)?;
            ops::i32_store(vm, 0, l34, 20u32, l23)?;
            ops::i32_store(vm, 0, l34, 24u32, l25)?;
            ops::i32_store(vm, 0, l34, 28u32, l27)?;
            ops::i32_store(vm, 0, l34, 32u32, l29)?;
            ops::i32_store(vm, 0, l34, 36u32, l31)?;
            ops::i32_store(vm, 0, l34, 40u32, l33)?;
            l35 = l34;
            l36 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l7)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    l39 = 1114112i64;
    l40 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_2;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l41, host)?;
    l42 = s_i32_0;
    l43 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l44 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l44 = s_i32_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l42, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l45 = 0i32;
                    l46 = 0i32;
                    l47 = 0i32;
                    l48 = 1i32;
                    l49 = 0i32;
                    l50 = 0i32;
                    l51 = 0i32;
                    l52 = 0i64;
                    l53 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l72, 1u32, l47)?;
                    ops::i32_store8(vm, 0, l72, 2u32, l48)?;
                    ops::i32_store8(vm, 0, l72, 3u32, l49)?;
                    ops::i32_store8(vm, 0, l72, 4u32, l50)?;
                    ops::i32_store8(vm, 0, l72, 5u32, l51)?;
                    ops::i32_store(vm, 0, l72, 8u32, l55)?;
                    ops::i32_store(vm, 0, l72, 12u32, l57)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l72, 16u32, l59)?;
                    ops::i32_store(vm, 0, l72, 20u32, l61)?;
                    ops::i32_store(vm, 0, l72, 24u32, l63)?;
                    ops::i32_store(vm, 0, l72, 28u32, l65)?;
                    ops::i32_store(vm, 0, l72, 32u32, l67)?;
                    ops::i32_store(vm, 0, l72, 36u32, l69)?;
                    ops::i32_store(vm, 0, l72, 40u32, l71)?;
                    l73 = l72;
                    l74 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store8(vm, 0, l75, 0u32, l45)?;
                    ops::i32_store(vm, 0, l75, 4u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l76);
                } else {
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l6, l42, l44, host)?;
    l77 = s_i64_0;
    l78 = l0;
    l79 = l6;
    l80 = l77;
    'blk_4: {
        if ops::i64_le_u(l79, l80) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l78, 4u32)?;
            s_i32_0 = ops::i64_le_u(l80, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l81 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l78, l79, l80, host)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l83 = s_i32_0;
            ops::i32_store8(vm, 0, l83, 0u32, l81)?;
            ops::i32_store(vm, 0, l83, 4u32, l82)?;
            s_i32_0 = l83;
        } else {
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l87 = s_i32_0;
            ops::i32_store8(vm, 0, l87, 0u32, l84)?;
            ops::i32_store(vm, 0, l87, 4u32, l86)?;
            s_i32_0 = l87;
        }
    }
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
            l89 = s_i32_0;
            s_i32_0 = l89;
        } else {
            l90 = 0i32;
            l91 = 0i32;
            l92 = 0i32;
            l93 = 1i32;
            l94 = 0i32;
            l95 = 0i32;
            l96 = 0i32;
            l97 = 0i64;
            l98 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            l102 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            l104 = l103;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l117 = s_i32_0;
            ops::i32_store8(vm, 0, l117, 0u32, l91)?;
            ops::i32_store8(vm, 0, l117, 1u32, l92)?;
            ops::i32_store8(vm, 0, l117, 2u32, l93)?;
            ops::i32_store8(vm, 0, l117, 3u32, l94)?;
            ops::i32_store8(vm, 0, l117, 4u32, l95)?;
            ops::i32_store8(vm, 0, l117, 5u32, l96)?;
            ops::i32_store(vm, 0, l117, 8u32, l100)?;
            ops::i32_store(vm, 0, l117, 12u32, l102)?;
            ops::i32_store(vm, 0, l117, 16u32, l104)?;
            ops::i32_store(vm, 0, l117, 20u32, l106)?;
            ops::i32_store(vm, 0, l117, 24u32, l108)?;
            ops::i32_store(vm, 0, l117, 28u32, l110)?;
            ops::i32_store(vm, 0, l117, 32u32, l112)?;
            ops::i32_store(vm, 0, l117, 36u32, l114)?;
            ops::i32_store(vm, 0, l117, 40u32, l116)?;
            l118 = l117;
            l119 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store8(vm, 0, l120, 0u32, l90)?;
            ops::i32_store(vm, 0, l120, 4u32, l118)?;
            ops::i64_store(vm, 0, l120, 8u32, l119)?;
            l121 = l120;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l121);
        }
    }
    l122 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l6, 1i64), host)?;
    l123 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l124 = l125;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
    l126 = l127;
    'blk_7: {
        if ops::i64_lt_u(l123, l77) != 0 {
            l128 = 1114112i64;
            l129 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_2;
            ops::i64_store(vm, 0, l130, 0u32, l128)?;
            ops::i64_store(vm, 0, l130, 8u32, l129)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l130, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l123 = ops::i64_add(l123, 1i64);
                } else {
                    l131 = 1114112i64;
                    l132 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l133 = s_i32_2;
                    ops::i64_store(vm, 0, l133, 0u32, l131)?;
                    ops::i64_store(vm, 0, l133, 8u32, l132)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l133, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l123, 1i64), host)?;
                            l134 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l135 = 0i32;
                                    l136 = 0i32;
                                    l137 = 0i32;
                                    l138 = 1i32;
                                    l139 = 0i32;
                                    l140 = 0i32;
                                    l141 = 0i32;
                                    l142 = 0i64;
                                    l143 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l144 = s_i32_0;
                                    ops::i64_store(vm, 0, l144, 0u32, l142)?;
                                    ops::i64_store(vm, 0, l144, 8u32, l143)?;
                                    l145 = l144;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l146 = s_i32_0;
                                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                    l147 = l146;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l148 = s_i32_0;
                                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                                    ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                                    l149 = l148;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l150 = s_i32_0;
                                    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                                    ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                                    l151 = l150;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l152 = s_i32_0;
                                    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                    ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                    l153 = l152;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l154 = s_i32_0;
                                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                                    ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                                    l155 = l154;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l156 = s_i32_0;
                                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                    ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                    l157 = l156;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l158 = s_i32_0;
                                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                    l159 = l158;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l160 = s_i32_0;
                                    ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                                    ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                                    l161 = l160;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l162 = s_i32_0;
                                    ops::i32_store8(vm, 0, l162, 0u32, l136)?;
                                    ops::i32_store8(vm, 0, l162, 1u32, l137)?;
                                    ops::i32_store8(vm, 0, l162, 2u32, l138)?;
                                    ops::i32_store8(vm, 0, l162, 3u32, l139)?;
                                    ops::i32_store8(vm, 0, l162, 4u32, l140)?;
                                    ops::i32_store8(vm, 0, l162, 5u32, l141)?;
                                    ops::i32_store(vm, 0, l162, 8u32, l145)?;
                                    ops::i32_store(vm, 0, l162, 12u32, l147)?;
                                    ops::i32_store(vm, 0, l162, 16u32, l149)?;
                                    ops::i32_store(vm, 0, l162, 20u32, l151)?;
                                    ops::i32_store(vm, 0, l162, 24u32, l153)?;
                                    ops::i32_store(vm, 0, l162, 28u32, l155)?;
                                    ops::i32_store(vm, 0, l162, 32u32, l157)?;
                                    ops::i32_store(vm, 0, l162, 36u32, l159)?;
                                    ops::i32_store(vm, 0, l162, 40u32, l161)?;
                                    l163 = l162;
                                    l164 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l165 = s_i32_0;
                                    ops::i32_store8(vm, 0, l165, 0u32, l135)?;
                                    ops::i32_store(vm, 0, l165, 4u32, l163)?;
                                    ops::i64_store(vm, 0, l165, 8u32, l164)?;
                                    l166 = l165;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l166);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
                            l126 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l126, host)?;
                            l124 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l134, 8u32)?;
                            l123 = s_i64_0;
                        } else {
                            l167 = 0i32;
                            l168 = 0i32;
                            l169 = 0i32;
                            l170 = 1i32;
                            l171 = 0i32;
                            l172 = 0i32;
                            l173 = 0i32;
                            l174 = 0i64;
                            l175 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l176 = s_i32_0;
                            ops::i64_store(vm, 0, l176, 0u32, l174)?;
                            ops::i64_store(vm, 0, l176, 8u32, l175)?;
                            l177 = l176;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l178 = s_i32_0;
                            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                            ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                            l179 = l178;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l180 = s_i32_0;
                            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                            ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                            l181 = l180;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l182 = s_i32_0;
                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                            ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                            l183 = l182;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l184 = s_i32_0;
                            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                            l185 = l184;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l186 = s_i32_0;
                            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                            ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                            l187 = l186;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l188 = s_i32_0;
                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                            l189 = l188;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l190 = s_i32_0;
                            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                            l191 = l190;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l192 = s_i32_0;
                            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                            ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                            l193 = l192;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l194 = s_i32_0;
                            ops::i32_store8(vm, 0, l194, 0u32, l168)?;
                            ops::i32_store8(vm, 0, l194, 1u32, l169)?;
                            ops::i32_store8(vm, 0, l194, 2u32, l170)?;
                            ops::i32_store8(vm, 0, l194, 3u32, l171)?;
                            ops::i32_store8(vm, 0, l194, 4u32, l172)?;
                            ops::i32_store8(vm, 0, l194, 5u32, l173)?;
                            ops::i32_store(vm, 0, l194, 8u32, l177)?;
                            ops::i32_store(vm, 0, l194, 12u32, l179)?;
                            ops::i32_store(vm, 0, l194, 16u32, l181)?;
                            ops::i32_store(vm, 0, l194, 20u32, l183)?;
                            ops::i32_store(vm, 0, l194, 24u32, l185)?;
                            ops::i32_store(vm, 0, l194, 28u32, l187)?;
                            ops::i32_store(vm, 0, l194, 32u32, l189)?;
                            ops::i32_store(vm, 0, l194, 36u32, l191)?;
                            ops::i32_store(vm, 0, l194, 40u32, l193)?;
                            l195 = l194;
                            l196 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l197 = s_i32_0;
                            ops::i32_store8(vm, 0, l197, 0u32, l167)?;
                            ops::i32_store(vm, 0, l197, 4u32, l195)?;
                            ops::i64_store(vm, 0, l197, 8u32, l196)?;
                            l198 = l197;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l198);
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l199 = s_i32_0;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l123, l77)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l123, host)?;
            l123 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l123, l77) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l200 = 1114112i64;
                    l201 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l202 = s_i32_2;
                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l202, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l123, 1i64), host)?;
            l203 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l203, 0u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l204 = 0i32;
                    l205 = 0i32;
                    l206 = 0i32;
                    l207 = 1i32;
                    l208 = 0i32;
                    l209 = 0i32;
                    l210 = 0i32;
                    l211 = 0i64;
                    l212 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l213 = s_i32_0;
                    ops::i64_store(vm, 0, l213, 0u32, l211)?;
                    ops::i64_store(vm, 0, l213, 8u32, l212)?;
                    l214 = l213;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l215 = s_i32_0;
                    ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
                    ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
                    l216 = l215;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l217 = s_i32_0;
                    ops::i32_store(vm, 0, l217, 0u32, ops::i32_add(l217, 16i32))?;
                    ops::i32_store(vm, 0, l217, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l217, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l217, 12u32, 1i32)?;
                    l218 = l217;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l219 = s_i32_0;
                    ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
                    ops::i32_store(vm, 0, l219, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l219, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
                    l220 = l219;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l221 = s_i32_0;
                    ops::i32_store(vm, 0, l221, 0u32, ops::i32_add(l221, 16i32))?;
                    ops::i32_store(vm, 0, l221, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l221, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l221, 12u32, 1i32)?;
                    l222 = l221;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l223 = s_i32_0;
                    ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                    ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                    l224 = l223;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l225 = s_i32_0;
                    ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                    ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                    l226 = l225;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l227 = s_i32_0;
                    ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                    ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                    l228 = l227;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l229 = s_i32_0;
                    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                    l230 = l229;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l231 = s_i32_0;
                    ops::i32_store8(vm, 0, l231, 0u32, l205)?;
                    ops::i32_store8(vm, 0, l231, 1u32, l206)?;
                    ops::i32_store8(vm, 0, l231, 2u32, l207)?;
                    ops::i32_store8(vm, 0, l231, 3u32, l208)?;
                    ops::i32_store8(vm, 0, l231, 4u32, l209)?;
                    ops::i32_store8(vm, 0, l231, 5u32, l210)?;
                    ops::i32_store(vm, 0, l231, 8u32, l214)?;
                    ops::i32_store(vm, 0, l231, 12u32, l216)?;
                    ops::i32_store(vm, 0, l231, 16u32, l218)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l231, 20u32, l220)?;
                    ops::i32_store(vm, 0, l231, 24u32, l222)?;
                    ops::i32_store(vm, 0, l231, 28u32, l224)?;
                    ops::i32_store(vm, 0, l231, 32u32, l226)?;
                    ops::i32_store(vm, 0, l231, 36u32, l228)?;
                    ops::i32_store(vm, 0, l231, 40u32, l230)?;
                    l232 = l231;
                    l233 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l234 = s_i32_0;
                    ops::i32_store8(vm, 0, l234, 0u32, l204)?;
                    ops::i32_store(vm, 0, l234, 4u32, l232)?;
                    ops::i64_store(vm, 0, l234, 8u32, l233)?;
                    l235 = l234;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l235);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l203, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l199, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l203, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l123 = s_i64_0;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l123, l77)) != 0 {
                        break 'blk_16;
                    }
                    l236 = 1114112i64;
                    l237 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l238 = s_i32_2;
                    ops::i64_store(vm, 0, l238, 0u32, l236)?;
                    ops::i64_store(vm, 0, l238, 8u32, l237)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l238, host)?;
                    l239 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l239, s_i32_1, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l123 = ops::i64_add(l123, 1i64);
                            break 'blk_16;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l239, s_i32_1, host)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l240 = 0i32;
                            l241 = 0i32;
                            l242 = 0i32;
                            l243 = 1i32;
                            l244 = 0i32;
                            l245 = 0i32;
                            l246 = 0i32;
                            l247 = 0i64;
                            l248 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l249 = s_i32_0;
                            ops::i64_store(vm, 0, l249, 0u32, l247)?;
                            ops::i64_store(vm, 0, l249, 8u32, l248)?;
                            l250 = l249;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l251 = s_i32_0;
                            ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                            ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                            l252 = l251;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l253 = s_i32_0;
                            ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                            ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                            l254 = l253;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l255 = s_i32_0;
                            ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                            ops::i32_store(vm, 0, l255, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                            l256 = l255;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l257 = s_i32_0;
                            ops::i32_store(vm, 0, l257, 0u32, ops::i32_add(l257, 16i32))?;
                            ops::i32_store(vm, 0, l257, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l257, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l257, 12u32, 1i32)?;
                            l258 = l257;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l259 = s_i32_0;
                            ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
                            ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
                            l260 = l259;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l261 = s_i32_0;
                            ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
                            ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
                            l262 = l261;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l263 = s_i32_0;
                            ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                            ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                            l264 = l263;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l265 = s_i32_0;
                            ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
                            ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
                            l266 = l265;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l267 = s_i32_0;
                            ops::i32_store8(vm, 0, l267, 0u32, l241)?;
                            ops::i32_store8(vm, 0, l267, 1u32, l242)?;
                            ops::i32_store8(vm, 0, l267, 2u32, l243)?;
                            ops::i32_store8(vm, 0, l267, 3u32, l244)?;
                            ops::i32_store8(vm, 0, l267, 4u32, l245)?;
                            ops::i32_store8(vm, 0, l267, 5u32, l246)?;
                            ops::i32_store(vm, 0, l267, 8u32, l250)?;
                            ops::i32_store(vm, 0, l267, 12u32, l252)?;
                            ops::i32_store(vm, 0, l267, 16u32, l254)?;
                            ops::i32_store(vm, 0, l267, 20u32, l256)?;
                            ops::i32_store(vm, 0, l267, 24u32, l258)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l267, 28u32, l260)?;
                            ops::i32_store(vm, 0, l267, 32u32, l262)?;
                            ops::i32_store(vm, 0, l267, 36u32, l264)?;
                            ops::i32_store(vm, 0, l267, 40u32, l266)?;
                            l268 = l267;
                            l269 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l270 = s_i32_0;
                            ops::i32_store8(vm, 0, l270, 0u32, l240)?;
                            ops::i32_store(vm, 0, l270, 4u32, l268)?;
                            ops::i64_store(vm, 0, l270, 8u32, l269)?;
                            l271 = l270;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l271);
                        } else {
                        }
                    }
                    l123 = ops::i64_add(l123, 1i64);
                    'blk_20: {
                        if ops::i64_ge_u(l123, l77) != 0 {
                            break 'blk_16;
                        } else {
                        }
                    }
                    l272 = 1114112i64;
                    l273 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l274 = s_i32_2;
                    ops::i64_store(vm, 0, l274, 0u32, l272)?;
                    ops::i64_store(vm, 0, l274, 8u32, l273)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l274, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l123, host)?;
                            l275 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l275, 8u32)?;
                            l123 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l123, host)?;
                            l276 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l276, 0u32)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l276, 4u32)?;
                                    l277 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l277, 8u32)?;
                                    l123 = s_i64_0;
                                } else {
                                    break 'blk_16;
                                }
                            }
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l123, l77) != 0 {
                            l278 = 1114112i64;
                            l279 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l280 = s_i32_2;
                            ops::i64_store(vm, 0, l280, 0u32, l278)?;
                            ops::i64_store(vm, 0, l280, 8u32, l279)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l123, l280, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l123 = ops::i64_add(l123, 1i64);
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l123, host)?;
                                    l281 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l281, 8u32)?;
                                    l123 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l282 = ops::i64_sub(l77, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l123, l282, host)?;
    l283 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l283, 0u32)?;
    l284 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l0, ops::i64_add(l6, 1i64), l282, host)?;
    l285 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l0, l123, l282, host)?;
    l286 = s_i32_0;
    l287 = 1i32;
    l288 = l43;
    l289 = l2;
    l290 = 1i32;
    l291 = l286;
    l292 = 0i32;
    vm.deduct_1(host)?;
    l293 = 1i32;
    l294 = 0i64;
    l295 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l296 = s_i32_0;
    ops::i64_store(vm, 0, l296, 0u32, l294)?;
    ops::i64_store(vm, 0, l296, 8u32, l295)?;
    l297 = l296;
    l298 = l124;
    l299 = l126;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l199, host)?;
    l300 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l301 = s_i32_0;
    ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
    ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
    l302 = l301;
    l303 = l284;
    l304 = l285;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l305 = s_i32_0;
    ops::i32_store(vm, 0, l305, 0u32, ops::i32_add(l305, 16i32))?;
    ops::i32_store(vm, 0, l305, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l305, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l305, 12u32, 1i32)?;
    l306 = l305;
    l307 = l122;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l308 = s_i32_0;
    ops::i32_store8(vm, 0, l308, 0u32, l288)?;
    ops::i32_store8(vm, 0, l308, 1u32, l289)?;
    ops::i32_store8(vm, 0, l308, 2u32, l290)?;
    ops::i32_store8(vm, 0, l308, 3u32, l291)?;
    ops::i32_store8(vm, 0, l308, 4u32, l292)?;
    ops::i32_store8(vm, 0, l308, 5u32, l293)?;
    ops::i32_store(vm, 0, l308, 8u32, l297)?;
    ops::i32_store(vm, 0, l308, 12u32, l298)?;
    ops::i32_store(vm, 0, l308, 16u32, l299)?;
    ops::i32_store(vm, 0, l308, 20u32, l300)?;
    ops::i32_store(vm, 0, l308, 24u32, l302)?;
    ops::i32_store(vm, 0, l308, 28u32, l303)?;
    ops::i32_store(vm, 0, l308, 32u32, l304)?;
    ops::i32_store(vm, 0, l308, 36u32, l306)?;
    ops::i32_store(vm, 0, l308, 40u32, l307)?;
    l309 = l308;
    l310 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l311 = s_i32_0;
    ops::i32_store8(vm, 0, l311, 0u32, l287)?;
    ops::i32_store(vm, 0, l311, 4u32, l309)?;
    ops::i64_store(vm, 0, l311, 8u32, l310)?;
    l312 = l311;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l312);
    }

    #[inline(never)]
    pub fn f_5cd7d0c4e390(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l7, 0i64) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, 0i64, l15, host)?;
    l16 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, s_i32_1, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l6, 0i64, 0i32, 0i32, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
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
                    l22 = l21;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l22);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l23 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l24 = 1i32;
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
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
            l29 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l29, l7) != 0 {
                    l30 = 1114112i64;
                    l31 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_2;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l29, l32, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l29 = ops::i64_add(l29, 1i64);
                        } else {
                            l33 = 1114112i64;
                            l34 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l35 = s_i32_2;
                            ops::i64_store(vm, 0, l35, 0u32, l33)?;
                            ops::i64_store(vm, 0, l35, 8u32, l34)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l29, l35, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l6, ops::i64_add(l29, 1i64), host)?;
                                    l36 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                                    l29 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l37 = l29;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l29, l7)) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, l29, host)?;
                    l29 = s_i64_0;
                    'blk_12: {
                        if ops::i64_ge_u(l29, l7) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l38 = 1114112i64;
                            l39 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_2;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l29, l40, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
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
                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l6, l29, s_i32_2, s_i32_3, host)?;
                    l29 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            l41 = l6;
            l42 = l37;
            l43 = l29;
            'blk_14: {
                if ops::i64_le_u(l42, l43) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l43, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l44 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l41, l42, l43, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l46 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    s_i32_0 = l46;
                } else {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                    s_i32_0 = l50;
                }
            }
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_0 = l53;
                }
            }
            l54 = s_i32_0;
            l55 = l6;
            l56 = l29;
            l57 = ops::i64_sub(l7, 1i64);
            'blk_17: {
                if ops::i64_le_u(l56, l57) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l57, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l58 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l55, l56, l57, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l58)?;
                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                    s_i32_0 = l60;
                } else {
                    l61 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store8(vm, 0, l64, 0u32, l61)?;
                    ops::i32_store(vm, 0, l64, 4u32, l63)?;
                    s_i32_0 = l64;
                }
            }
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l66, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    s_i32_0 = l67;
                }
            }
            l68 = s_i32_0;
            l69 = l0;
            l70 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            l71 = s_i32_0;
            l72 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 3u32)?;
            l73 = s_i32_0;
            l74 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 20u32)?;
            l75 = s_i32_0;
            l76 = l54;
            s_i32_0 = ops::i32_load(vm, 0, l23, 28u32)?;
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 32u32)?;
            l78 = s_i32_0;
            l79 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, l69)?;
            ops::i32_store(vm, 0, l80, 4u32, l70)?;
            ops::i32_store8(vm, 0, l80, 8u32, l71)?;
            ops::i32_store8(vm, 0, l80, 9u32, l72)?;
            ops::i32_store8(vm, 0, l80, 10u32, l73)?;
            ops::i32_store8(vm, 0, l80, 11u32, l74)?;
            ops::i32_store(vm, 0, l80, 12u32, l75)?;
            ops::i32_store(vm, 0, l80, 16u32, l76)?;
            ops::i32_store(vm, 0, l80, 20u32, l77)?;
            ops::i32_store(vm, 0, l80, 24u32, l78)?;
            ops::i32_store(vm, 0, l80, 28u32, l79)?;
            l81 = l80;
            l82 = 1i32;
            l83 = l81;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l84, 16u32, l83)?;
            l85 = l84;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l86 = s_i32_0;
            ops::i32_store8(vm, 0, l86, 0u32, l82)?;
            ops::i32_store(vm, 0, l86, 4u32, l85)?;
            l87 = l86;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l87);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l6, 0i64, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l89 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l92 = s_i32_0;
            ops::i32_store8(vm, 0, l92, 0u32, l89)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l92, 4u32, l91)?;
            l93 = l92;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l6, 0i64, l7, host)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
    l95 = s_i32_0;
    'blk_21: {
        if l4 != 0 {
            s_i32_0 = ops::i32_ne(l95, l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l96 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l99 = s_i32_0;
            ops::i32_store8(vm, 0, l99, 0u32, l96)?;
            ops::i32_store(vm, 0, l99, 4u32, l98)?;
            l100 = l99;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l100);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
    l101 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l101, l1, host)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l101, l1, host)?;
            l101 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l6, host)?;
    vm.deduct_1(host)?;
    l102 = s_i32_0;
    l103 = l0;
    l104 = l1;
    l105 = l95;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 1u32)?;
    l106 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l102, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l102, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 2u32)?;
    l108 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    l110 = l109;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l111 = s_i32_0;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    l112 = l111;
    l113 = l101;
    s_i32_2 = ops::i32_load(vm, 0, l102, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l102, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l114 = s_i32_0;
    l115 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l103)?;
    ops::i32_store(vm, 0, l116, 4u32, l104)?;
    ops::i32_store8(vm, 0, l116, 8u32, l105)?;
    ops::i32_store8(vm, 0, l116, 9u32, l106)?;
    ops::i32_store8(vm, 0, l116, 10u32, l107)?;
    ops::i32_store8(vm, 0, l116, 11u32, l108)?;
    ops::i32_store(vm, 0, l116, 12u32, l110)?;
    ops::i32_store(vm, 0, l116, 16u32, l112)?;
    ops::i32_store(vm, 0, l116, 20u32, l113)?;
    ops::i32_store(vm, 0, l116, 24u32, l114)?;
    ops::i32_store(vm, 0, l116, 28u32, l115)?;
    l117 = l116;
    l118 = 1i32;
    l119 = l117;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
    ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l120, 16u32, l119)?;
    l121 = l120;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l122 = s_i32_0;
    ops::i32_store8(vm, 0, l122, 0u32, l118)?;
    ops::i32_store(vm, 0, l122, 4u32, l121)?;
    l123 = l122;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_24eee3bd3033(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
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
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
            l8 = l0;
            l9 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l10 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_le_u(l9, l10) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l10, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l11 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l8, l9, l10, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    s_i32_0 = l13;
                } else {
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                }
            }
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, l19, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
            l20 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l23, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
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
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l24 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, s_i32_1, host)?;
            l25 = l0;
            l26 = 2i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l27 = ops::i64_extend_i32_u(s_i32_0);
            'blk_13: {
                if ops::i64_le_u(l26, l27) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l27, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l28 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l25, l26, l27, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l28)?;
                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                    s_i32_0 = l30;
                } else {
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l31)?;
                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l36 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l24, l36, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l24, host)?;
            l37 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l37);
        } else {
        }
    }
    l38 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_ffd12ec1d41f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_add(ops::i64_extend_i32_u(s_i32_1), 32i64)), host)?;
    l6 = s_i32_0;
    s_i32_0 = l6;
    'blk_1: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l2, l7, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, s_i32_1, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, l4, host)?;
    s_i32_0 = l6;
    'blk_3: {
        if l0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_593499bb363d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l6 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
    l7 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l7, host)?;
            l7 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l7, l5) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l8 = 1114112i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l7, l10, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_3 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l7, s_i32_2, s_i32_3, host)?;
            l11 = s_i64_0;
            l12 = l0;
            l13 = l7;
            l14 = l11;
            'blk_5: {
                if ops::i64_le_u(l13, l14) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l14, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l12, l13, l14, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l23 = s_i32_0;
                    l24 = 0i32;
                    'blk_8: {
                        if l6 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l23, 1i64, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l24 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_11: {
                        if ops::i32_eqz(l24) != 0 {
                            l26 = 0i32;
                            l27 = 0i64;
                            'blk_12: {
                                'blk_13: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_12;
                                    }
                                    l28 = l27;
                                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                                    'blk_14: {
                                        if ops::i64_lt_u(l28, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l29 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l3, l28, host)?;
                                            l30 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l31 = s_i32_0;
                                            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
                                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                                            s_i32_0 = l31;
                                        } else {
                                            l32 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l33 = s_i32_0;
                                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                            l34 = l33;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l35 = s_i32_0;
                                            ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                                            s_i32_0 = l35;
                                        }
                                    }
                                    l36 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                                            l37 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l37, l23, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l38 = s_i32_0;
                                    'blk_16: {
                                        if l38 != 0 {
                                            l26 = 1i32;
                                            break 'blk_12;
                                        } else {
                                        }
                                    }
                                    l27 = ops::i64_add(l27, 1i64);
                                    continue 'blk_13;
                                    break 'blk_13;
                                }
                            }
                            'blk_17: {
                                if ops::i32_eqz(l26) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l3, l23, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l4, l23, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l7 = l11;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l3, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    l40 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_2f2ed3532e4b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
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
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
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
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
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
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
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
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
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
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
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
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l1, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l4;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 4u32, l8)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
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
            ops::i32_store(vm, 0, l20, 0u32, l14)?;
            ops::i32_store8(vm, 0, l20, 4u32, l15)?;
            ops::i32_store(vm, 0, l20, 8u32, l17)?;
            ops::i32_store(vm, 0, l20, 12u32, l19)?;
            l21 = l20;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l25, 64i64, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l27, 64i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l30 = s_i32_0;
    l31 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l31, l30) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l29, ops::i32_mul(l31, 4i32)), 0u32)?;
            l32 = s_i32_0;
            'blk_5: {
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                l33 = 1114112i64;
                l34 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l35 = s_i32_4;
                ops::i64_store(vm, 0, l35, 0u32, l33)?;
                ops::i64_store(vm, 0, l35, 8u32, l34)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l32, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l4, 1i32, s_i32_2, 0i32, l35, 1i32, s_i32_6, host)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l4 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l37 = l4;
                        l38 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                        ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                        l40 = l39;
                        s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                        l41 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l42 = s_i32_0;
                        ops::i32_store(vm, 0, l42, 0u32, l37)?;
                        ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                        ops::i32_store(vm, 0, l42, 8u32, l40)?;
                        ops::i32_store(vm, 0, l42, 12u32, l41)?;
                        l43 = l42;
                        vm.set_mapped_i32(g_map, 0usize, l3)?;
                        return Ok(l43);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l4, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l51 = l4;
                                    l52 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                    ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                    ops::i32_store(vm, 0, l56, 8u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 12u32, l55)?;
                                    l57 = l56;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l57);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            'blk_13: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l59 = 1114112i64;
                                    l60 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l61 = s_i32_2;
                                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 0i64, l61, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l62 = 1114112i64;
                                            l63 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l64 = s_i32_2;
                                            ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 2i64, l64, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l65 = 1114112i64;
                            l66 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l67 = s_i32_2;
                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l58, 1i64, l67, host)?;
                            l68 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l4, l68, l2, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l71 = l4;
                                    l72 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    l74 = l73;
                                    s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
                                    l75 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store(vm, 0, l76, 0u32, l71)?;
                                    ops::i32_store8(vm, 0, l76, 4u32, l72)?;
                                    ops::i32_store(vm, 0, l76, 8u32, l74)?;
                                    ops::i32_store(vm, 0, l76, 12u32, l75)?;
                                    l77 = l76;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l77);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
                            l78 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l78, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                            'blk_18: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l80 = 1114112i64;
                                    l81 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l82 = s_i32_2;
                                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l79, 0i64, l82, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l4, l49, host)?;
                                    l83 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
                                    l4 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                                    'blk_20: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l84 = l4;
                                            l85 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            vm.deduct_1(host)?;
                                            l86 = s_i32_0;
                                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                            l87 = l86;
                                            s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                                            l88 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l89 = s_i32_0;
                                            ops::i32_store(vm, 0, l89, 0u32, l84)?;
                                            ops::i32_store8(vm, 0, l89, 4u32, l85)?;
                                            ops::i32_store(vm, 0, l89, 8u32, l87)?;
                                            ops::i32_store(vm, 0, l89, 12u32, l88)?;
                                            l90 = l89;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l90);
                                        } else {
                                        }
                                    }
                                    s_i32_2 = ops::i32_load(vm, 0, l83, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l68, 1i32, s_i32_2, l78, host)?;
                                    vm.deduct_1(host)?;
                                    l78 = s_i32_0;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l68, l69, l78, 0i32, 1i32, host)?;
                            l91 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 0u32)?;
                                    l93 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                                    l94 = s_i32_0;
                                    l95 = 0i32;
                                    'blk_22: {
                                        'blk_23: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l95, l94) != 0 {
                                                break 'blk_22;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l93, ops::i32_mul(l95, 4i32)), 0u32)?;
                                            l96 = s_i32_0;
                                            'blk_24: {
                                                s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                                                l97 = s_i32_0;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l97, host)?;
                                                l98 = s_i64_0;
                                                l99 = l98;
                                                s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                'blk_25: {
                                                    if ops::i64_lt_u(l99, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l100 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l24, l99, host)?;
                                                        l101 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l102 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l102, 0u32, l100)?;
                                                        ops::i32_store(vm, 0, l102, 4u32, l101)?;
                                                        s_i32_0 = l102;
                                                    } else {
                                                        l103 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l104 = s_i32_0;
                                                        ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                                        ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                                        l105 = l104;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l106 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l106, 0u32, l103)?;
                                                        ops::i32_store(vm, 0, l106, 4u32, l105)?;
                                                        s_i32_0 = l106;
                                                    }
                                                }
                                                l107 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l107, 0u32)?;
                                                'blk_26: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                                                        l108 = s_i32_0;
                                                        s_i32_0 = l108;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l109 = s_i32_0;
                                                        ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                                        ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                                        s_i32_0 = l109;
                                                    }
                                                }
                                                l110 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l110, l97, host)?;
                                                'blk_27: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                        l111 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l111, l110, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l111, l97, host)?;
                                                        l112 = l98;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l111, host)?;
                                                        l113 = s_i32_0;
                                                        s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                        'blk_28: {
                                                            if ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l24, l112, l113, host)?;
                                                                l114 = 1i32;
                                                                l115 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l116 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l116, 0u32, l114)?;
                                                                ops::i32_store8(vm, 0, l116, 1u32, l115)?;
                                                                s_i32_0 = l116;
                                                            } else {
                                                                l117 = 0i32;
                                                                l118 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l119 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l119, 0u32, l117)?;
                                                                ops::i32_store8(vm, 0, l119, 1u32, l118)?;
                                                                s_i32_0 = l119;
                                                            }
                                                        }
                                                        l120 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
                                                        'blk_29: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 1u32)?;
                                                                l121 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l22, l96, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l95 = ops::i32_add(l95, 1i32);
                                            continue 'blk_23;
                                            break 'blk_23;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_30: {
                                if l2 != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l68, l69, l78, 1i32, 1i32, host)?;
                                    l122 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                                            l123 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                                            l124 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                                            l125 = s_i32_0;
                                            l126 = 0i32;
                                            'blk_32: {
                                                'blk_33: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l126, l125) != 0 {
                                                        break 'blk_32;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l124, ops::i32_mul(l126, 4i32)), 0u32)?;
                                                    l127 = s_i32_0;
                                                    'blk_34: {
                                                        s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
                                                        l128 = s_i32_0;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l128, host)?;
                                                        l129 = s_i64_0;
                                                        l130 = l129;
                                                        s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                        'blk_35: {
                                                            if ops::i64_lt_u(l130, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l131 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l26, l130, host)?;
                                                                l132 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l133 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l133, 0u32, l131)?;
                                                                ops::i32_store(vm, 0, l133, 4u32, l132)?;
                                                                s_i32_0 = l133;
                                                            } else {
                                                                l134 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l135 = s_i32_0;
                                                                ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                                                ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                                                l136 = l135;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l137 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l137, 0u32, l134)?;
                                                                ops::i32_store(vm, 0, l137, 4u32, l136)?;
                                                                s_i32_0 = l137;
                                                            }
                                                        }
                                                        l138 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
                                                        'blk_36: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                                                                l139 = s_i32_0;
                                                                s_i32_0 = l139;
                                                            } else {
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l140 = s_i32_0;
                                                                ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                                                                ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                                                                s_i32_0 = l140;
                                                            }
                                                        }
                                                        l141 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l141, l128, host)?;
                                                        'blk_37: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                                l142 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l142, l141, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l142, l128, host)?;
                                                                l143 = l129;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l142, host)?;
                                                                l144 = s_i32_0;
                                                                s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                                'blk_38: {
                                                                    if ops::i64_lt_u(l143, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l26, l143, l144, host)?;
                                                                        l145 = 1i32;
                                                                        l146 = 0i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l147 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l147, 0u32, l145)?;
                                                                        ops::i32_store8(vm, 0, l147, 1u32, l146)?;
                                                                        s_i32_0 = l147;
                                                                    } else {
                                                                        l148 = 0i32;
                                                                        l149 = 2i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l150 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l150, 0u32, l148)?;
                                                                        ops::i32_store8(vm, 0, l150, 1u32, l149)?;
                                                                        s_i32_0 = l150;
                                                                    }
                                                                }
                                                                l151 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l151, 0u32)?;
                                                                'blk_39: {
                                                                    if s_i32_0 != 0 {
                                                                    } else {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l151, 1u32)?;
                                                                        l152 = s_i32_0;
                                                                    }
                                                                }
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l23, l127, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l126 = ops::i32_add(l126, 1i32);
                                                    continue 'blk_33;
                                                    break 'blk_33;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l31 = ops::i32_add(l31, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 2i64, host)?;
    l153 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l154 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l154, 4u32)?;
    'blk_40: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l156 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l157 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l159 = s_i32_0;
            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
            l158 = l159;
            l160 = 0i32;
            l161 = l154;
            s_i32_0 = ops::i32_load(vm, 0, l161, 0u32)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l161, 4u32)?;
            l163 = s_i32_0;
            l164 = 0i32;
            'blk_41: {
                'blk_42: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l164, l163) != 0 {
                        break 'blk_41;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l162, ops::i32_mul(l164, 4i32)), 0u32)?;
                    l165 = s_i32_0;
                    'blk_43: {
                        s_i32_0 = ops::i32_load(vm, 0, l165, 12u32)?;
                        l166 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l166, 0u32)?;
                        l167 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l166, 4u32)?;
                        l168 = s_i32_0;
                        l169 = 0i32;
                        'blk_44: {
                            'blk_45: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l169, l168) != 0 {
                                    break 'blk_44;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l167, ops::i32_mul(l169, 4i32)), 0u32)?;
                                l170 = s_i32_0;
                                'blk_46: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l158, l170, host)?;
                                    l158 = s_i32_0;
                                }
                                l169 = ops::i32_add(l169, 1i32);
                                continue 'blk_45;
                                break 'blk_45;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l165, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l155, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l165, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l156, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l165, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l157, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l165, 10u32)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                l160 = 1i32;
                            } else {
                            }
                        }
                    }
                    l164 = ops::i32_add(l164, 1i32);
                    continue 'blk_42;
                    break 'blk_42;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l155, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l5, host)?;
            l171 = s_i32_0;
            vm.deduct_1(host)?;
            l172 = 0i32;
            l173 = 0i32;
            l174 = 1i32;
            l175 = l160;
            l176 = 1i32;
            l177 = 1i32;
            l178 = 0i64;
            l179 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l180 = s_i32_1;
            ops::i64_store(vm, 0, l180, 0u32, l178)?;
            ops::i64_store(vm, 0, l180, 8u32, l179)?;
            l181 = l180;
            l182 = l5;
            l183 = l1;
            l184 = l158;
            l185 = l171;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l156, host)?;
            l186 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l157, host)?;
            l187 = s_i32_1;
            l188 = l154;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l189 = s_i32_1;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            l190 = l189;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l191 = s_i32_1;
            ops::i32_store8(vm, 0, l191, 0u32, l172)?;
            ops::i32_store8(vm, 0, l191, 1u32, l173)?;
            ops::i32_store8(vm, 0, l191, 2u32, l174)?;
            ops::i32_store8(vm, 0, l191, 3u32, l175)?;
            ops::i32_store8(vm, 0, l191, 4u32, l176)?;
            ops::i32_store8(vm, 0, l191, 5u32, l177)?;
            ops::i32_store(vm, 0, l191, 8u32, l181)?;
            ops::i32_store(vm, 0, l191, 12u32, l182)?;
            ops::i32_store(vm, 0, l191, 16u32, l183)?;
            ops::i32_store(vm, 0, l191, 20u32, l184)?;
            ops::i32_store(vm, 0, l191, 24u32, l185)?;
            ops::i32_store(vm, 0, l191, 28u32, l186)?;
            ops::i32_store(vm, 0, l191, 32u32, l187)?;
            ops::i32_store(vm, 0, l191, 36u32, l188)?;
            ops::i32_store(vm, 0, l191, 40u32, l190)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l153, l191, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l23, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l192 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l192, 4u32)?;
    'blk_48: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l193 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l194 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l195 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
            l196 = l197;
            l198 = 0i32;
            l199 = l192;
            s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
            l200 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
            vm.deduct_1(host)?;
            l201 = s_i32_0;
            l202 = 0i32;
            'blk_49: {
                'blk_50: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l202, l201) != 0 {
                        break 'blk_49;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l200, ops::i32_mul(l202, 4i32)), 0u32)?;
                    l203 = s_i32_0;
                    'blk_51: {
                        s_i32_0 = ops::i32_load(vm, 0, l203, 12u32)?;
                        l204 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l204, 0u32)?;
                        l205 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l204, 4u32)?;
                        l206 = s_i32_0;
                        l207 = 0i32;
                        'blk_52: {
                            'blk_53: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l207, l206) != 0 {
                                    break 'blk_52;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l205, ops::i32_mul(l207, 4i32)), 0u32)?;
                                l208 = s_i32_0;
                                'blk_54: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l196, l208, host)?;
                                    l196 = s_i32_0;
                                }
                                l207 = ops::i32_add(l207, 1i32);
                                continue 'blk_53;
                                break 'blk_53;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l203, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l193, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l203, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l194, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l203, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l195, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l203, 10u32)?;
                        'blk_55: {
                            if s_i32_0 != 0 {
                                l198 = 1i32;
                            } else {
                            }
                        }
                    }
                    l202 = ops::i32_add(l202, 1i32);
                    continue 'blk_50;
                    break 'blk_50;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l193, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l5, host)?;
            l209 = s_i32_0;
            l210 = 1i32;
            l211 = 0i32;
            l212 = 1i32;
            l213 = l198;
            l214 = 1i32;
            l215 = 1i32;
            l216 = 0i64;
            l217 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l218 = s_i32_1;
            ops::i64_store(vm, 0, l218, 0u32, l216)?;
            ops::i64_store(vm, 0, l218, 8u32, l217)?;
            l219 = l218;
            l220 = l5;
            l221 = l1;
            l222 = l196;
            l223 = l209;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l194, host)?;
            l224 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l195, host)?;
            l225 = s_i32_1;
            l226 = l192;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l227 = s_i32_1;
            ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
            ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
            l228 = l227;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l229 = s_i32_1;
            ops::i32_store8(vm, 0, l229, 0u32, l210)?;
            ops::i32_store8(vm, 0, l229, 1u32, l211)?;
            ops::i32_store8(vm, 0, l229, 2u32, l212)?;
            ops::i32_store8(vm, 0, l229, 3u32, l213)?;
            ops::i32_store8(vm, 0, l229, 4u32, l214)?;
            ops::i32_store8(vm, 0, l229, 5u32, l215)?;
            ops::i32_store(vm, 0, l229, 8u32, l219)?;
            ops::i32_store(vm, 0, l229, 12u32, l220)?;
            ops::i32_store(vm, 0, l229, 16u32, l221)?;
            ops::i32_store(vm, 0, l229, 20u32, l222)?;
            ops::i32_store(vm, 0, l229, 24u32, l223)?;
            ops::i32_store(vm, 0, l229, 28u32, l224)?;
            ops::i32_store(vm, 0, l229, 32u32, l225)?;
            ops::i32_store(vm, 0, l229, 36u32, l226)?;
            ops::i32_store(vm, 0, l229, 40u32, l228)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l153, l229, host)?;
        } else {
        }
    }
    l230 = l4;
    l231 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l153, host)?;
    l232 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
    ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
    l234 = l233;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l235 = s_i32_0;
    ops::i32_store(vm, 0, l235, 0u32, l230)?;
    ops::i32_store8(vm, 0, l235, 4u32, l231)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l235, 8u32, l232)?;
    ops::i32_store(vm, 0, l235, 12u32, l234)?;
    l236 = l235;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l236);
    }

    #[inline(never)]
    pub fn f_2426c6d5a5e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, s_i32_2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store8(vm, 0, l11, 5u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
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
                s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                s_i32_4 = ops::i32_load(vm, 0, l17, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_4, host)?;
                l18 = 1114112i64;
                l19 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l20 = s_i32_6;
                ops::i64_store(vm, 0, l20, 0u32, l18)?;
                ops::i64_store(vm, 0, l20, 8u32, l19)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l3, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l20, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l22 = l3;
                        l23 = 0i32;
                        l24 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l25 = s_i32_0;
                        ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                        ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                        l26 = l25;
                        s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store(vm, 0, l28, 0u32, l22)?;
                        ops::i32_store8(vm, 0, l28, 4u32, l23)?;
                        ops::i32_store8(vm, 0, l28, 5u32, l24)?;
                        ops::i32_store(vm, 0, l28, 8u32, l26)?;
                        ops::i32_store(vm, 0, l28, 12u32, l27)?;
                        l29 = l28;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l29);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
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
                            s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l35 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l35, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l35, host)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                                    l3 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l37 = l3;
                                            l38 = 0i32;
                                            l39 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                            l41 = l40;
                                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                            l42 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l43 = s_i32_0;
                                            ops::i32_store(vm, 0, l43, 0u32, l37)?;
                                            ops::i32_store8(vm, 0, l43, 4u32, l38)?;
                                            ops::i32_store8(vm, 0, l43, 5u32, l39)?;
                                            ops::i32_store(vm, 0, l43, 8u32, l41)?;
                                            ops::i32_store(vm, 0, l43, 12u32, l42)?;
                                            l44 = l43;
                                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                                            return Ok(l44);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                            l45 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l36, 8u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                                    s_i32_0 = ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1));
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l46 = l3;
                                                    l47 = 1i32;
                                                    l48 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                    l51 = l50;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store(vm, 0, l52, 0u32, l46)?;
                                                    ops::i32_store8(vm, 0, l52, 4u32, l47)?;
                                                    ops::i32_store8(vm, 0, l52, 5u32, l48)?;
                                                    ops::i32_store(vm, 0, l52, 8u32, l49)?;
                                                    ops::i32_store(vm, 0, l52, 12u32, l51)?;
                                                    l53 = l52;
                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                    return Ok(l53);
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
    l54 = l3;
    l55 = 1i32;
    l56 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    l60 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i32_store(vm, 0, l61, 0u32, l54)?;
    ops::i32_store8(vm, 0, l61, 4u32, l55)?;
    ops::i32_store8(vm, 0, l61, 5u32, l56)?;
    ops::i32_store(vm, 0, l61, 8u32, l58)?;
    ops::i32_store(vm, 0, l61, 12u32, l60)?;
    l62 = l61;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l62);
    }

    #[inline(never)]
    pub fn f_e74f7f3d9d52(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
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
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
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
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, 0i32, 128i64, host)?;
    l5 = s_i32_0;
    l6 = 68i64;
    l7 = 1i32;
    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l6, l7, host)?;
            l8 = 1i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            s_i32_0 = l10;
        } else {
            l11 = 0i32;
            l12 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
            ops::i32_store8(vm, 0, l13, 1u32, l12)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 1u32)?;
            l15 = s_i32_0;
        }
    }
    l16 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
                l21 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                'blk_6: {
                    if ops::i32_ne(l21, s_i32_1) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l21, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l22 = ops::i64_sub(ops::i64_extend_i32_u(l21), 2512i64);
                        l23 = l22;
                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l24 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l5, l23, host)?;
                                l25 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                l26 = s_i32_0;
                                ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                                ops::i32_store8(vm, 0, l26, 1u32, l25)?;
                                s_i32_0 = l26;
                            } else {
                                l27 = 0i32;
                                l28 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                l29 = s_i32_0;
                                ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                                ops::i32_store8(vm, 0, l29, 1u32, l28)?;
                                s_i32_0 = l29;
                            }
                        }
                        l30 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l30, 1u32)?;
                                l31 = s_i32_0;
                                s_i32_0 = l31;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l32 = s_i32_0;
                        'blk_10: {
                            if ops::i32_eqz(l32) != 0 {
                                l33 = l22;
                                l34 = 1i32;
                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l33, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l33, l34, host)?;
                                        l35 = 1i32;
                                        l36 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l37 = s_i32_0;
                                        ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                                        ops::i32_store8(vm, 0, l37, 1u32, l36)?;
                                        s_i32_0 = l37;
                                    } else {
                                        l38 = 0i32;
                                        l39 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l40 = s_i32_0;
                                        ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                                        ops::i32_store8(vm, 0, l40, 1u32, l39)?;
                                        s_i32_0 = l40;
                                    }
                                }
                                l41 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l41, 1u32)?;
                                        l42 = s_i32_0;
                                    }
                                }
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, l20, host)?;
                            } else {
                            }
                        }
                        s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                        'blk_13: {
                            if ops::i32_eq(l21, s_i32_1) != 0 {
                                l43 = 24i64;
                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                'blk_14: {
                                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l44 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l5, l43, host)?;
                                        l45 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l46 = s_i32_0;
                                        ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                                        ops::i32_store8(vm, 0, l46, 1u32, l45)?;
                                        s_i32_0 = l46;
                                    } else {
                                        l47 = 0i32;
                                        l48 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                        l49 = s_i32_0;
                                        ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                        ops::i32_store8(vm, 0, l49, 1u32, l48)?;
                                        s_i32_0 = l49;
                                    }
                                }
                                l50 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l50, 1u32)?;
                                        l51 = s_i32_0;
                                        s_i32_0 = l51;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                l52 = s_i32_0;
                                'blk_16: {
                                    if ops::i32_eqz(l52) != 0 {
                                        l53 = 24i64;
                                        l54 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                        'blk_17: {
                                            if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l53, l54, host)?;
                                                l55 = 1i32;
                                                l56 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l57 = s_i32_0;
                                                ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                                ops::i32_store8(vm, 0, l57, 1u32, l56)?;
                                                s_i32_0 = l57;
                                            } else {
                                                l58 = 0i32;
                                                l59 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l60 = s_i32_0;
                                                ops::i32_store8(vm, 0, l60, 0u32, l58)?;
                                                ops::i32_store8(vm, 0, l60, 1u32, l59)?;
                                                s_i32_0 = l60;
                                            }
                                        }
                                        l61 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l61, 1u32)?;
                                                l62 = s_i32_0;
                                            }
                                        }
                                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
                                    } else {
                                    }
                                }
                            } else {
                                s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                                'blk_19: {
                                    if ops::i32_eq(l21, s_i32_1) != 0 {
                                        l63 = 23i64;
                                        s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                        'blk_20: {
                                            if ops::i64_lt_u(l63, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l64 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l5, l63, host)?;
                                                l65 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l66 = s_i32_0;
                                                ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                                                ops::i32_store8(vm, 0, l66, 1u32, l65)?;
                                                s_i32_0 = l66;
                                            } else {
                                                l67 = 0i32;
                                                l68 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                l69 = s_i32_0;
                                                ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                                ops::i32_store8(vm, 0, l69, 1u32, l68)?;
                                                s_i32_0 = l69;
                                            }
                                        }
                                        l70 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                        'blk_21: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l70, 1u32)?;
                                                l71 = s_i32_0;
                                                s_i32_0 = l71;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        l72 = s_i32_0;
                                        'blk_22: {
                                            if ops::i32_eqz(l72) != 0 {
                                                l73 = 23i64;
                                                l74 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                                                'blk_23: {
                                                    if ops::i64_lt_u(l73, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 4usize, l5, l73, l74, host)?;
                                                        l75 = 1i32;
                                                        l76 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l77 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l77, 0u32, l75)?;
                                                        ops::i32_store8(vm, 0, l77, 1u32, l76)?;
                                                        s_i32_0 = l77;
                                                    } else {
                                                        l78 = 0i32;
                                                        l79 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                        l80 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                                                        ops::i32_store8(vm, 0, l80, 1u32, l79)?;
                                                        s_i32_0 = l80;
                                                    }
                                                }
                                                l81 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
                                                'blk_24: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l81, 1u32)?;
                                                        l82 = s_i32_0;
                                                    }
                                                }
                                                s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, s_i32_1, host)?;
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
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 512i64), host)?;
    l84 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
    l85 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
    l86 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l88 = s_i32_0;
    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
    ops::i32_store(vm, 0, l88, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l88, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l88, 16u32, l85)?;
    ops::i32_store(vm, 0, l88, 20u32, l86)?;
    ops::i32_store(vm, 0, l88, 24u32, l87)?;
    l89 = l88;
    l90 = l83;
    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
    l91 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
    l92 = s_i32_0;
    l93 = 0i32;
    'blk_25: {
        'blk_26: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l93, l92) != 0 {
                break 'blk_25;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l91, ops::i32_mul(l93, 4i32)), 0u32)?;
            l94 = s_i32_0;
            'blk_27: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
                l95 = s_i32_0;
                l96 = l89;
                s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                l97 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                l98 = s_i32_0;
                l99 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l99, l98) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l97, ops::i32_mul(l99, 4i32)), 0u32)?;
                        l100 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l3, l94, l100, host)?;
                            l101 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 4u32)?;
                            'blk_31: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l102 = l3;
                                    l103 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 12u32)?;
                                    l104 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, l102)?;
                                    ops::i32_store8(vm, 0, l105, 4u32, l103)?;
                                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                                    l106 = l105;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l106);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l101, 8u32)?;
                            l107 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
                            l108 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                            l109 = s_i32_0;
                            l110 = 0i32;
                            'blk_32: {
                                'blk_33: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l110, l109) != 0 {
                                        break 'blk_32;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l108, ops::i32_mul(l110, 4i32)), 0u32)?;
                                    l111 = s_i32_0;
                                    'blk_34: {
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l112, host)?;
                                        'blk_35: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                                        s_i32_4 = ops::i32_load(vm, 0, l111, 0u32)?;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_4, host)?;
                                        l113 = 1114112i64;
                                        l114 = 0i64;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l115 = s_i32_6;
                                        ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                        ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, 1i32, s_i32_2, 1i32, s_i32_4, 0i32, l115, host)?;
                                        l116 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l116, 4u32)?;
                                        'blk_36: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l117 = l3;
                                                l118 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l116, 12u32)?;
                                                l119 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                l120 = s_i32_0;
                                                ops::i32_store(vm, 0, l120, 0u32, l117)?;
                                                ops::i32_store8(vm, 0, l120, 4u32, l118)?;
                                                ops::i32_store(vm, 0, l120, 8u32, l119)?;
                                                l121 = l120;
                                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                return Ok(l121);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        'blk_37: {
                                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l3, l112, host)?;
                                        l122 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                        'blk_38: {
                                            if s_i32_0 != 0 {
                                                l123 = l3;
                                                l124 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                                                l125 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                l126 = s_i32_0;
                                                ops::i32_store(vm, 0, l126, 0u32, l123)?;
                                                ops::i32_store8(vm, 0, l126, 4u32, l124)?;
                                                ops::i32_store(vm, 0, l126, 8u32, l125)?;
                                                l127 = l126;
                                                vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                return Ok(l127);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                        'blk_39: {
                                            if s_i32_0 != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                                        l128 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l128, host)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l128, host)?;
                                            }
                                        }
                                        'blk_41: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
                                        l129 = s_i32_0;
                                        l130 = 1114112i64;
                                        l131 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l132 = s_i32_2;
                                        ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                        ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l128, 0i64, l132, host)?;
                                        s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, host)?;
                                        'blk_42: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l129, s_i32_1, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l129, l128, host)?;
                                                s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l129, s_i32_1, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l129, l128, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l129, host)?;
                                        l133 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
                                        l134 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l134, 0u32)?;
                                        l135 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
                                        l136 = s_i32_0;
                                        l137 = 0i32;
                                        'blk_43: {
                                            'blk_44: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l137, l136) != 0 {
                                                    break 'blk_43;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l135, ops::i32_mul(l137, 4i32)), 0u32)?;
                                                l138 = s_i32_0;
                                                'blk_45: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l138, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    l139 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l141 = s_i32_0;
                                                    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                                                    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                                                    l140 = l141;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l139, host)?;
                                                    'blk_46: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l3, l139, host)?;
                                                            l142 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                                                            l3 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    l143 = l3;
                                                                    l144 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l142, 8u32)?;
                                                                    l145 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                                    l146 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l146, 0u32, l143)?;
                                                                    ops::i32_store8(vm, 0, l146, 4u32, l144)?;
                                                                    ops::i32_store(vm, 0, l146, 8u32, l145)?;
                                                                    l147 = l146;
                                                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                                                    return Ok(l147);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                                            'blk_48: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_45;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l142, 8u32)?;
                                                            l140 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l138, 12u32)?;
                                                            l148 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                                                            l149 = s_i32_0;
                                                            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                                                            ops::i32_store(vm, 0, l149, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l149, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l149, 16u32, l148)?;
                                                            l140 = l149;
                                                        }
                                                    }
                                                    l150 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                    l151 = ops::i64_extend_i32_u(s_i32_0);
                                                    l152 = 0i64;
                                                    'blk_49: {
                                                        'blk_50: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l152, l151)) != 0 {
                                                                break 'blk_49;
                                                            }
                                                            l153 = l152;
                                                            s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                            'blk_51: {
                                                                if ops::i64_lt_u(l153, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l154 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l95, l153, host)?;
                                                                    l155 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                    l156 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l156, 0u32, l154)?;
                                                                    ops::i32_store(vm, 0, l156, 4u32, l155)?;
                                                                    s_i32_0 = l156;
                                                                } else {
                                                                    l157 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l158 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                                                    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                                                    l159 = l158;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                    l160 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l160, 0u32, l157)?;
                                                                    ops::i32_store(vm, 0, l160, 4u32, l159)?;
                                                                    s_i32_0 = l160;
                                                                }
                                                            }
                                                            l161 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
                                                            'blk_52: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l161, 4u32)?;
                                                                    l162 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l162, l140, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            l163 = s_i32_0;
                                                            'blk_53: {
                                                                if l163 != 0 {
                                                                    l150 = 1i32;
                                                                    break 'blk_49;
                                                                } else {
                                                                }
                                                            }
                                                            l152 = ops::i64_add(l152, 1i64);
                                                            continue 'blk_50;
                                                            break 'blk_50;
                                                        }
                                                    }
                                                    'blk_54: {
                                                        if l150 != 0 {
                                                            break 'blk_45;
                                                        } else {
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l95, l140, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, l94, host)?;
                                                    l164 = l140;
                                                    s_i32_0 = ops::i32_load(vm, 0, l164, 0u32)?;
                                                    l165 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
                                                    l166 = s_i32_0;
                                                    l167 = 0i32;
                                                    'blk_55: {
                                                        'blk_56: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l167, l166) != 0 {
                                                                break 'blk_55;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l165, ops::i32_mul(l167, 4i32)), 0u32)?;
                                                            l168 = s_i32_0;
                                                            'blk_57: {
                                                                s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, l168, host)?;
                                                            }
                                                            l167 = ops::i32_add(l167, 1i32);
                                                            continue 'blk_56;
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l84, l133, host)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
                                                }
                                                l137 = ops::i32_add(l137, 1i32);
                                                continue 'blk_44;
                                                break 'blk_44;
                                            }
                                        }
                                    }
                                    l110 = ops::i32_add(l110, 1i32);
                                    continue 'blk_33;
                                    break 'blk_33;
                                }
                            }
                        }
                        l99 = ops::i32_add(l99, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
            }
            l93 = ops::i32_add(l93, 1i32);
            continue 'blk_26;
            break 'blk_26;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l84, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l84, l1, host)?;
    l169 = l3;
    l170 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l84, host)?;
    l171 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l172 = s_i32_0;
    ops::i32_store(vm, 0, l172, 0u32, l169)?;
    ops::i32_store8(vm, 0, l172, 4u32, l170)?;
    ops::i32_store(vm, 0, l172, 8u32, l171)?;
    l173 = l172;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l173);
    }

    #[inline(never)]
    pub fn f_ba50eb99cce0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l3 = 2228427i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l7 = 2228427i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l9, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l10, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_8a0556910ed5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l2, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l9 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l8, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_8: {
                        if ops::i32_eq(l8, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l8, s_i32_1);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, s_i32_2, s_i32_3, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_eq(l8, s_i32_1) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_13;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l13 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_15: {
                                if ops::i32_eq(l13, s_i32_1) != 0 {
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
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l14 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_befd86f8944b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l47: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l6, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, 0i64, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, ops::i64_sub(l6, 1i64), l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l14 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
    l15 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, l15, host)?;
    l16 = s_i64_0;
    l17 = ops::i64_sub(l6, 1i64);
    'blk_4: {
        if ops::i64_gt_u(l16, l17) != 0 {
            l18 = l3;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 24i64, host)?;
            l20 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l21, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l21, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l21, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l21, 20u32, 95i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, l21, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l0, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l20, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l20, host)?;
            l19 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, ops::i64_add(l6, 16i64), host)?;
    l22 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l22, s_i32_1, host)?;
    s_i32_0 = l22;
    'blk_6: {
        if l1 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, s_i32_1, host)?;
    l23 = l5;
    l24 = l15;
    l25 = l16;
    'blk_7: {
        if ops::i64_le_u(l24, l25) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = ops::i64_le_u(l25, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l26 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l23, l24, l25, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l26)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            s_i32_0 = l28;
        } else {
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
            l34 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, l34, host)?;
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, s_i32_1, host)?;
    l35 = l5;
    l36 = l16;
    l37 = l17;
    'blk_10: {
        if ops::i64_le_u(l36, l37) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
            s_i32_0 = ops::i64_le_u(l37, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l38 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l35, l36, l37, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            s_i32_0 = l40;
        } else {
            l41 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            s_i32_0 = l44;
        }
    }
    vm.deduct_1(host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l22, l46, host)?;
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l22, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l22, host)?;
    l47 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_33b5628ae443(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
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
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l5;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l6)?;
            ops::i32_store8(vm, 0, l15, 4u32, l7)?;
            ops::i32_store(vm, 0, l15, 8u32, l9)?;
            ops::i32_store8(vm, 0, l15, 12u32, l10)?;
            ops::i32_store(vm, 0, l15, 16u32, l12)?;
            ops::i32_store(vm, 0, l15, 20u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l5;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l21 = s_i32_0;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l19)?;
            ops::i32_store8(vm, 0, l27, 4u32, l20)?;
            ops::i32_store(vm, 0, l27, 8u32, l21)?;
            ops::i32_store8(vm, 0, l27, 12u32, l22)?;
            ops::i32_store(vm, 0, l27, 16u32, l24)?;
            ops::i32_store(vm, 0, l27, 20u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l29 = l5;
            l30 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            l33 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l29)?;
            ops::i32_store8(vm, 0, l37, 4u32, l30)?;
            ops::i32_store(vm, 0, l37, 8u32, l32)?;
            ops::i32_store8(vm, 0, l37, 12u32, l33)?;
            ops::i32_store(vm, 0, l37, 16u32, l34)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l37, 20u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l17, l2, host)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l40 = l5;
            l41 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l42 = s_i32_0;
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l40)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l48, 4u32, l41)?;
            ops::i32_store(vm, 0, l48, 8u32, l42)?;
            ops::i32_store8(vm, 0, l48, 12u32, l43)?;
            ops::i32_store(vm, 0, l48, 16u32, l45)?;
            ops::i32_store(vm, 0, l48, 20u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l50 = l5;
            l51 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, l50)?;
            ops::i32_store8(vm, 0, l59, 4u32, l51)?;
            ops::i32_store(vm, 0, l59, 8u32, l53)?;
            ops::i32_store8(vm, 0, l59, 12u32, l54)?;
            ops::i32_store(vm, 0, l59, 16u32, l56)?;
            ops::i32_store(vm, 0, l59, 20u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
    l61 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l61, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l63 = 1114112i64;
            l64 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_2;
            ops::i64_store(vm, 0, l65, 0u32, l63)?;
            ops::i64_store(vm, 0, l65, 8u32, l64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l62, 0i64, l65, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            l66 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l67 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l5, l1, host)?;
                    l69 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l70 = l5;
                            l71 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            l72 = s_i32_0;
                            l73 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                            l75 = l74;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l76 = s_i32_0;
                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                            l77 = l76;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, l70)?;
                            ops::i32_store8(vm, 0, l78, 4u32, l71)?;
                            ops::i32_store(vm, 0, l78, 8u32, l72)?;
                            ops::i32_store8(vm, 0, l78, 12u32, l73)?;
                            ops::i32_store(vm, 0, l78, 16u32, l75)?;
                            ops::i32_store(vm, 0, l78, 20u32, l77)?;
                            l79 = l78;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l79);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
                            'blk_11: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l81 = 1114112i64;
                                    l82 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l83 = s_i32_2;
                                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l80, 0i64, l83, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l66 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_13: {
                        if ops::i32_eqz(l66) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l5, l17, host)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l85 = l5;
                                    l86 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 12u32)?;
                                    l87 = s_i32_0;
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    l92 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, l85)?;
                                    ops::i32_store8(vm, 0, l93, 4u32, l86)?;
                                    ops::i32_store(vm, 0, l93, 8u32, l87)?;
                                    ops::i32_store8(vm, 0, l93, 12u32, l88)?;
                                    ops::i32_store(vm, 0, l93, 16u32, l90)?;
                                    ops::i32_store(vm, 0, l93, 20u32, l92)?;
                                    l94 = l93;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l94);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                            l67 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l17, l66, l67, l61, host)?;
            l61 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l17, l1, l61, l2, 0i32, host)?;
    l95 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l96 = l5;
            vm.deduct_1(host)?;
            l97 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            l99 = l98;
            l100 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            l102 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            l104 = l103;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, l96)?;
            ops::i32_store8(vm, 0, l105, 4u32, l97)?;
            ops::i32_store(vm, 0, l105, 8u32, l99)?;
            ops::i32_store8(vm, 0, l105, 12u32, l100)?;
            ops::i32_store(vm, 0, l105, 16u32, l102)?;
            ops::i32_store(vm, 0, l105, 20u32, l104)?;
            l106 = l105;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l106);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l107 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
    l109 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
    l110 = s_i32_0;
    l111 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l111, l110) != 0 {
                break 'blk_16;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l109, ops::i32_mul(l111, 4i32)), 0u32)?;
            l112 = s_i32_0;
            'blk_18: {
                'blk_19: {
                    if ops::i32_eqz(l2) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l112, 8u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_20: {
                    if s_i32_0 != 0 {
                        break 'blk_18;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 18usize, 24i64, host)?;
                l113 = s_i32_0;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                l114 = s_i32_1;
                ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                ops::i32_store(vm, 0, l114, 4u32, 10i32)?;
                ops::i32_store(vm, 0, l114, 8u32, 10i32)?;
                ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                ops::i64_store(vm, 0, l114, 16u32, 7232614358460819236i64)?;
                ops::i32_store8(vm, 0, l114, 24u32, 99i32)?;
                ops::i32_store8(vm, 0, l114, 25u32, 95i32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l113, l114, host)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l17, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l113, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l113, host)?;
                l115 = s_i32_0;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 8u32)?;
                l116 = s_i32_1;
                l117 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 9u32)?;
                l118 = s_i32_1;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 10u32)?;
                l119 = s_i32_1;
                l120 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l112, 9u32)?;
                l121 = s_i32_1;
                l122 = l1;
                l123 = l115;
                l124 = l115;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l125 = s_i32_1;
                ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                ops::i32_store(vm, 0, l125, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l125, 16u32, l124)?;
                l126 = l125;
                s_i32_1 = ops::i32_load(vm, 0, l112, 12u32)?;
                l127 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 16u32)?;
                l128 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 20u32)?;
                l129 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l112, 24u32)?;
                l130 = s_i32_1;
                l131 = l112;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l132 = s_i32_1;
                ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l132, 16u32, l131)?;
                l133 = l132;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l134 = s_i32_1;
                ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                l135 = l134;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l136 = s_i32_1;
                ops::i32_store8(vm, 0, l136, 0u32, l116)?;
                ops::i32_store8(vm, 0, l136, 1u32, l117)?;
                ops::i32_store8(vm, 0, l136, 2u32, l118)?;
                ops::i32_store8(vm, 0, l136, 3u32, l119)?;
                ops::i32_store8(vm, 0, l136, 4u32, l120)?;
                ops::i32_store8(vm, 0, l136, 5u32, l121)?;
                ops::i32_store(vm, 0, l136, 8u32, l122)?;
                ops::i32_store(vm, 0, l136, 12u32, l123)?;
                ops::i32_store(vm, 0, l136, 16u32, l126)?;
                ops::i32_store(vm, 0, l136, 20u32, l127)?;
                ops::i32_store(vm, 0, l136, 24u32, l128)?;
                ops::i32_store(vm, 0, l136, 28u32, l129)?;
                ops::i32_store(vm, 0, l136, 32u32, l130)?;
                ops::i32_store(vm, 0, l136, 36u32, l133)?;
                ops::i32_store(vm, 0, l136, 40u32, l135)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l107, l136, host)?;
            }
            l111 = ops::i32_add(l111, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l137 = l5;
    l138 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
    l140 = l139;
    l141 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
    l143 = l142;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l107, host)?;
    l144 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l137)?;
    ops::i32_store8(vm, 0, l145, 4u32, l138)?;
    ops::i32_store(vm, 0, l145, 8u32, l140)?;
    ops::i32_store8(vm, 0, l145, 12u32, l141)?;
    ops::i32_store(vm, 0, l145, 16u32, l143)?;
    ops::i32_store(vm, 0, l145, 20u32, l144)?;
    l146 = l145;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_ce78b5ebbb4d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    l8 = ops::i64_add(l1, 1i64);
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            'blk_2: {
                if ops::i64_lt_u(l8, l2) != 0 {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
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
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = 3i64;
        } else {
            s_i64_0 = 2i64;
        }
    }
    l12 = s_i64_0;
    l13 = ops::i64_add(l1, l12);
    'blk_4: {
        if ops::i64_gt_u(l13, l2) != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l13;
        }
    }
    l14 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_b51f009593b6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = 0i64;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l5, l2, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_6;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l10, s_i32_1);
                        }
                    }
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l15 = s_i64_0;
                    l16 = l0;
                    l17 = l4;
                    l18 = l5;
                    'blk_16: {
                        if ops::i64_le_u(l17, l18) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l18, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l16, l17, l18, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            s_i32_0 = l21;
                        } else {
                            l22 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                            l24 = l23;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            s_i32_0 = l25;
                        }
                    }
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l27 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l27, host)?;
                        } else {
                        }
                    }
                    l28 = l0;
                    l29 = l5;
                    l30 = l15;
                    'blk_19: {
                        if ops::i64_le_u(l29, l30) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l30, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l28, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l39, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                            'blk_22: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l6 = 1i32;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l40, host)?;
                        } else {
                        }
                    }
                    l4 = l15;
                    l5 = l15;
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l6) != 0 {
            l41 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l41);
        } else {
        }
    }
    l42 = l0;
    l43 = l4;
    l44 = l2;
    'blk_24: {
        if ops::i64_le_u(l43, l44) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l42, l43, l44, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        } else {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l53, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l54 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_1a2d05002b11(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l3 = 2228427i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l5, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l7 = 2228427i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l9, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l10, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_08f715333a67(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 96i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 100i32)?;
    l4 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 115i32)?;
    l6 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l6)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_2;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, 0i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l9, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l10, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l10, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l10, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l10, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l11 = 2228427i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l13, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l14 = s_i32_1;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l14, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l14, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l15 = 2228427i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l17, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l18, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l18, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l19, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l19, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l19, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l19, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l19, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l19, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l20 = s_i32_1;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l20, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l20, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l20, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l20, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l20, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l21, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l21, 17u32, 107i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l23 = s_i32_1;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l23, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l23, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l23, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l23, 26u32, 99i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l23, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l23, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l24 = s_i32_1;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l24, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l24, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l25 = s_i32_1;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l25, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l25, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l25, 18u32, 114i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l25, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l26 = s_i32_1;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l26, 17u32, 101i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    l27 = 2228427i64;
    l28 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l29 = s_i32_1;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l29, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l30 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_fa41448e046f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 100i32)?;
    l3 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 115i32)?;
    l5 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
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
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                l22 = 1114112i64;
                l23 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l24 = s_i32_4;
                ops::i64_store(vm, 0, l24, 0u32, l22)?;
                ops::i64_store(vm, 0, l24, 8u32, l23)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l8, 1i32, s_i32_2, 0i32, l24, 1i32, s_i32_6, host)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l26 = l8;
                        l27 = 0i32;
                        l28 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l29 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, l26)?;
                        ops::i32_store8(vm, 0, l30, 4u32, l27)?;
                        ops::i32_store8(vm, 0, l30, 5u32, l28)?;
                        ops::i32_store(vm, 0, l30, 8u32, l29)?;
                        l31 = l30;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l31);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l33 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                l34 = s_i32_0;
                l35 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l35, l34) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                        l36 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l37, host)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, l37, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l39 = l8;
                                    l40 = 0i32;
                                    l41 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, l39)?;
                                    ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                                    ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                                    l44 = l43;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                            'blk_12: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l46 = 1114112i64;
                                    l47 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l48 = s_i32_2;
                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l45, 0i64, l48, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l49 = 1114112i64;
                                            l50 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l51 = s_i32_2;
                                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l45, 2i64, l51, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l8, l37, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l53 = l8;
                                    l54 = 0i32;
                                    l55 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store(vm, 0, l57, 0u32, l53)?;
                                    ops::i32_store8(vm, 0, l57, 4u32, l54)?;
                                    ops::i32_store8(vm, 0, l57, 5u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                                    l58 = l57;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l58);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l59 = s_i32_1;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l59, 16u32, 7152953590211110244i64)?;
                            ops::i32_store8(vm, 0, l59, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l59, 25u32, 68i32)?;
                            ops::i32_store8(vm, 0, l59, 26u32, 99i32)?;
                            ops::i32_store8(vm, 0, l59, 27u32, 116i32)?;
                            ops::i32_store8(vm, 0, l59, 28u32, 102i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l59, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l15 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l60 = s_i32_1;
                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                    ops::i32_store(vm, 0, l60, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l60, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l60, 16u32, 7152953590211112549i64)?;
                                    ops::i32_store8(vm, 0, l60, 24u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l60, 25u32, 68i32)?;
                                    ops::i32_store8(vm, 0, l60, 26u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l60, 27u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l60, 28u32, 102i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l60, host)?;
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
                                    l61 = l8;
                                    l62 = 1i32;
                                    l63 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                    l65 = l64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, l61)?;
                                    ops::i32_store8(vm, 0, l66, 4u32, l62)?;
                                    ops::i32_store8(vm, 0, l66, 5u32, l63)?;
                                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                    l67 = l66;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l67);
                                } else {
                                }
                            }
                        }
                        l35 = ops::i32_add(l35, 1i32);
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
    l68 = l8;
    l69 = 1i32;
    'blk_20: {
        if l15 != 0 {
            s_i32_0 = l16;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, l68)?;
    ops::i32_store8(vm, 0, l73, 4u32, l69)?;
    ops::i32_store8(vm, 0, l73, 5u32, l70)?;
    ops::i32_store(vm, 0, l73, 8u32, l72)?;
    l74 = l73;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_dc8a69634de6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            l18 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = l20;
        } else {
            l21 = 0i32;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_d62d4c7aaa7a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 2i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 1114112i64;
                    l8 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_2;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l9, host)?;
                    l10 = 2228427i64;
                    l11 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_1;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l12, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l13 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_5f9e7ecaad6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 1i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_596d5afe3da8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l13 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l18, host)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l18, host)?;
                        l12 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l18, host)?;
                    } else {
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l19 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            l20 = l19;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l13, l20, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                } else {
                    l24 = 0i32;
                    l25 = 0i64;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = l31;
                } else {
                    break 'blk_6;
                }
            }
            l32 = s_i32_0;
            l19 = ops::i64_add(l19, 1i64);
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_1, 1i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l34 = l3;
                    l35 = 0i32;
                    l36 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l35)?;
                    ops::i32_store8(vm, 0, l38, 5u32, l36)?;
                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    'blk_12: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l42 = 1114112i64;
                            l43 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_2;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l41, 0i64, l44, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l45 = l3;
                            l46 = 1i32;
                            l47 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l46)?;
                            ops::i32_store8(vm, 0, l50, 5u32, l47)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l53 = l3;
                            l54 = 1i32;
                            l55 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l53)?;
                            ops::i32_store8(vm, 0, l58, 4u32, l54)?;
                            ops::i32_store8(vm, 0, l58, 5u32, l55)?;
                            ops::i32_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l60 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                    l62 = s_i32_0;
                    l63 = 0i32;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l63, l62) != 0 {
                                break 'blk_15;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 4i32)), 0u32)?;
                            l64 = s_i32_0;
                            'blk_17: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l64, host)?;
                                'blk_18: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l64, host)?;
                                        l12 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l64, host)?;
                                    } else {
                                    }
                                }
                            }
                            l63 = ops::i32_add(l63, 1i32);
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                } else {
                }
            }
            vm.deduct_1(host)?;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l65 = l3;
    l66 = 1i32;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l65)?;
    ops::i32_store8(vm, 0, l70, 4u32, l66)?;
    ops::i32_store8(vm, 0, l70, 5u32, l67)?;
    ops::i32_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l71);
    }

}
