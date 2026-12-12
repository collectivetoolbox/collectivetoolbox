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

//! Generated native Rust WebAssembly substitute chunk `85900_04292_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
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
    pub fn f_c905f2ea34aa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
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
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                    'blk_17: {
                                        if ops::i32_ne(l19, s_i32_1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_30: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l26, s_i32_1);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_32: {
                if ops::i32_eq(l26, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l26, s_i32_1);
                }
            }
            vm.deduct_1(host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 251i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                    l19 = l26;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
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
                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    'blk_40: {
                        if ops::i32_eq(l54, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l58, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_41: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l17 = 1i32;
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            'blk_42: {
                                if ops::i32_eq(l54, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                    'blk_43: {
                                        if ops::i32_eq(l54, s_i32_1) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                            'blk_44: {
                                                if ops::i32_eq(l58, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                                                    'blk_45: {
                                                        if ops::i32_eq(l58, s_i32_1) != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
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
                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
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
                                            vm.deduct_1(host)?;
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
                                                    ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                                    s_i32_0 = l69;
                                                } else {
                                                    l70 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l71 = s_i32_0;
                                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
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
                                            l19 = 263i32;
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
            vm.deduct_1(host)?;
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
    pub fn f_22ef41a91b2a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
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
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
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
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_23: {
                        if ops::i32_eq(l14, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l14, s_i32_1);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_25: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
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
                                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                                    vm.deduct_1(host)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l46, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l46, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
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
            vm.deduct_1(host)?;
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
    pub fn f_6cc2b20c847e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 271i32, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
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
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 1i64), l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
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
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            l15 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l18 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l19 = s_i32_0;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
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
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l25 = s_i32_0;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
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
    l30 = 263i32;
    l31 = ops::i64_add(l23, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i32_store(vm, 0, l32, 4u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    return Ok(l33);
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

    #[inline(never)]
    pub fn f_fb1ad65b2f5b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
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
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l6, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l6, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l6, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l6, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l6, 53u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l12, host)?;
    l13 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l13, s_i32_2, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = l2;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = l2;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l22, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l22, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l22, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l22, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l22, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l22, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l22, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l22, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l23, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l23, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l23, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l23, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l23, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l23, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l23, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l20)?;
            ops::i32_store8(vm, 0, l25, 4u32, l21)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(l26);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            vm.deduct_1(host)?;
            l27 = l2;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l29, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l29, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l29, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l30, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l30, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l30, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l30, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l30, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l30, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l27)?;
            ops::i32_store8(vm, 0, l32, 4u32, l28)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l34 = 0i32;
    l35 = 1114112i64;
    l36 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_2;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l37, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l38 = l1;
    l39 = l3;
    l40 = 1114112i64;
    l41 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_2;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l42, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l43, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l43, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l45 = l2;
                    l46 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l46)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l38 = s_i32_0;
                    l39 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l38, l39, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l52 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l39, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l52, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l53 = s_i32_0;
            l54 = l2;
            l55 = 0i32;
            l56 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l54)?;
            ops::i32_store8(vm, 0, l57, 4u32, l55)?;
            ops::i32_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            return Ok(l58);
        }
    }
    l50 = s_i32_0;
    'blk_12: {
        if l34 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l59 = 1114112i64;
                    l60 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_2;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l61, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l62 = l2;
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l64, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l64, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l65, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l65, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l65, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l65, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l65, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l65, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 31i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l66, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l66, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l66, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l66, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l66, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l66, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l66, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l66, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l66, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l66, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l62)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l63)?;
                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    return Ok(l69);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_15: {
        if ops::i64_ne(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l70 = l2;
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l72, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l72, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l72, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l72, 40u32, 8243122676036563822i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l73 = s_i32_1;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l73, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l73, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l73, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l73, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l73, 28u32, 114i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l72, l73, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l74 = s_i32_1;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l74, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l74, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l74, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l74, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l74, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l74, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l74, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l75 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, l70)?;
            ops::i32_store8(vm, 0, l76, 4u32, l71)?;
            ops::i32_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            return Ok(l77);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l78 = 1114112i64;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l50, 0i64, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l81 = 1114112i64;
            l82 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_2;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l50, 0i64, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l84, host)?;
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l86 = l2;
                    l87 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                    l88 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, l86)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l89, 4u32, l87)?;
                    ops::i32_store(vm, 0, l89, 8u32, l88)?;
                    l90 = l89;
                    return Ok(l90);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                    l91 = s_i32_0;
                    l92 = 1114112i64;
                    vm.deduct_1(host)?;
                    l93 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l94 = s_i32_2;
                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l91, 0i64, l94, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l95 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                    'blk_20: {
                        if ops::i32_ge_u(l95, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l95, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            'blk_22: {
                                if ops::i32_eq(l95, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                    'blk_23: {
                                        if ops::i32_eq(l95, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                            'blk_24: {
                                                if ops::i32_eq(l95, s_i32_1) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                    'blk_25: {
                                                        if ops::i32_eq(l95, s_i32_1) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                                                            s_i32_0 = ops::i32_eq(l95, s_i32_1);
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
                    l96 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l96) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l91, host)?;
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
                            l50 = l91;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l50, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l50, l97, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l99 = l2;
                    l100 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                    l101 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, l99)?;
                    ops::i32_store8(vm, 0, l102, 4u32, l100)?;
                    ops::i32_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    return Ok(l103);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
            l50 = s_i32_0;
        } else {
        }
    }
    l104 = l2;
    l105 = 1i32;
    vm.deduct_1(host)?;
    l106 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l107 = s_i32_0;
    ops::i32_store(vm, 0, l107, 0u32, l104)?;
    ops::i32_store8(vm, 0, l107, 4u32, l105)?;
    ops::i32_store(vm, 0, l107, 8u32, l106)?;
    l108 = l107;
    return Ok(l108);
    }

    #[inline(never)]
    pub fn f_aff5cf9b4f39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 7165055622724282226i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l7, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 28u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l8, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l8, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l8, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l3, 0i64, l14, host)?;
    l15 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l15, s_i32_1, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l16) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
            l17 = 8589934592i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l19, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l2, l15, s_i32_2, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l21 = l2;
                    l22 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l24, 4u32, l22)?;
                    ops::i32_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    return Ok(l25);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
            l16 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l16) != 0 {
            l26 = l2;
            l27 = 1i32;
            l28 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l26)?;
            ops::i32_store8(vm, 0, l29, 4u32, l27)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l31 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l31, s_i32_1, host)?;
    l32 = l3;
    l33 = 1i64;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l33, l34) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            s_i32_0 = ops::i64_le_u(l34, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l35 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l32, l33, l34, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l35)?;
            ops::i32_store(vm, 0, l37, 4u32, l36)?;
            s_i32_0 = l37;
        } else {
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l38)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            s_i32_0 = l41;
        }
    }
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l43 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l31, l43, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l31, host)?;
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l44, 0i64, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l46 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l2, s_i32_1, host)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l48 = l2;
                    l49 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store8(vm, 0, l51, 4u32, l49)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            l53 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
            l54 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l55 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l54, l55) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l55, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l56 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l53, l54, l55, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l56)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    s_i32_0 = l58;
                } else {
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                    s_i32_0 = l62;
                }
            }
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l64, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    s_i32_0 = l65;
                }
            }
            l3 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l66 = l2;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l68, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l68, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l68, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l68, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l68, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l68, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l68, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l69, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l69, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l69, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l69, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l69, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l69, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l68, l69, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l70 = s_i32_1;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l70, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l70, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l70, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l72, 4u32, l67)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    return Ok(l73);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l74 = s_i32_0;
                    l75 = l2;
                    l76 = 0i32;
                    l77 = l74;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l75)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l76)?;
                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    return Ok(l79);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l80 = l2;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l82, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l83, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l83, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 25u32, 115i32)?;
            ops::i32_store8(vm, 0, l83, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l83, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l83, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l82, l83, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l84, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l84, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l84, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l85 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, l80)?;
            ops::i32_store8(vm, 0, l86, 4u32, l81)?;
            ops::i32_store(vm, 0, l86, 8u32, l85)?;
            l87 = l86;
            return Ok(l87);
        } else {
        }
    }
    l88 = l2;
    l89 = 1i32;
    l90 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, l88)?;
    ops::i32_store8(vm, 0, l91, 4u32, l89)?;
    ops::i32_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_2a08715399ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, s_i32_2, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l3;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 4u32, l5)?;
            ops::i32_store8(vm, 0, l8, 5u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l15 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l15, host)?;
                        l16 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l17 = l3;
                                l18 = 0i32;
                                l19 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                                l20 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l21 = s_i32_0;
                                ops::i32_store(vm, 0, l21, 0u32, l17)?;
                                ops::i32_store8(vm, 0, l21, 4u32, l18)?;
                                ops::i32_store8(vm, 0, l21, 5u32, l19)?;
                                ops::i32_store(vm, 0, l21, 8u32, l20)?;
                                l22 = l21;
                                return Ok(l22);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l23 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l24 = l3;
                                        l25 = 1i32;
                                        l26 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l27 = s_i32_0;
                                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                        ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                        l28 = l27;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l29 = s_i32_0;
                                        ops::i32_store(vm, 0, l29, 0u32, l24)?;
                                        ops::i32_store8(vm, 0, l29, 4u32, l25)?;
                                        ops::i32_store8(vm, 0, l29, 5u32, l26)?;
                                        ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                        l30 = l29;
                                        return Ok(l30);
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
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l31 = l3;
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
    }

    #[inline(never)]
    pub fn f_ba1f6b22d37a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 32i64;
            l4 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_1;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l5, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l6 = 126i64;
                    l7 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l8 = s_i32_1;
                    ops::i64_store(vm, 0, l8, 0u32, l6)?;
                    ops::i64_store(vm, 0, l8, 8u32, l7)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    l9 = l0;
                    l10 = 1i32;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store8(vm, 0, l14, 4u32, l10)?;
                    ops::i32_store8(vm, 0, l14, 5u32, l11)?;
                    ops::i32_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l16 = l0;
                    l17 = 1i32;
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l21, 4u32, l17)?;
                    ops::i32_store8(vm, 0, l21, 5u32, l18)?;
                    ops::i32_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    return Ok(l22);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
    l23 = 1114112i64;
    l24 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_6;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, 1i32, s_i32_2, 1i32, l1, 0i32, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = l27;
            l29 = 0i32;
            l30 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            l31 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l28)?;
            ops::i32_store8(vm, 0, l32, 4u32, l29)?;
            ops::i32_store8(vm, 0, l32, 5u32, l30)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    l34 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l40 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l40, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l27, l40, s_i32_2, 1i32, host)?;
                        l41 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                        l27 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l42 = l41;
                                return Ok(l42);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l41, 5u32)?;
                        l43 = s_i32_0;
                        'blk_11: {
                            if ops::i32_eqz(l43) != 0 {
                                s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l27, l40, s_i32_2, 1i32, host)?;
                                l44 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
                                'blk_12: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l45 = l44;
                                        return Ok(l45);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l44, 5u32)?;
                                l43 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_13: {
                            if l43 != 0 {
                                l34 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l27, l40, host)?;
                                l46 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l46, 4u32)?;
                                'blk_14: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l46, 5u32)?;
                                    }
                                }
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l47 = l46;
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
            }
            l38 = ops::i32_add(l38, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l48 = l27;
    l49 = 1i32;
    l50 = ops::i32_eqz(l34);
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
    }

    #[inline(never)]
    pub fn f_479644712411(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l4 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, s_i32_1, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_df9d62c189a7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l5 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l5, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_5: {
                                if ops::i32_eq(l5, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                    'blk_6: {
                                        if ops::i32_eq(l5, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eq(l5, s_i32_1);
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
    'blk_7: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_8: {
        if ops::i32_ge_u(l5, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l5, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l5, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l5, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_13: {
        if ops::i32_eq(l5, s_i32_1) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_14: {
                if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                    l8 = 1114112i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 2i64, l10, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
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
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_2cc3c6b43465(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
    l5 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l3)?;
    ops::i32_store(vm, 0, l7, 20u32, l4)?;
    ops::i32_store(vm, 0, l7, 24u32, l5)?;
    ops::i32_store(vm, 0, l7, 28u32, l6)?;
    l8 = l7;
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
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l2, l1, l12, host)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l14 = l13;
                        return Ok(l14);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l13, 5u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l15 = l2;
                        l16 = 1i32;
                        l17 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l18 = s_i32_0;
                        ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                        ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                        l19 = l18;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l20 = s_i32_0;
                        ops::i32_store(vm, 0, l20, 0u32, l15)?;
                        ops::i32_store8(vm, 0, l20, 4u32, l16)?;
                        ops::i32_store8(vm, 0, l20, 5u32, l17)?;
                        ops::i32_store(vm, 0, l20, 8u32, l19)?;
                        l21 = l20;
                        return Ok(l21);
                    } else {
                    }
                }
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l22, 16u32, 7453010347959800622i64)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l24, 16u32, 46i32)?;
    ops::i32_store8(vm, 0, l24, 17u32, 68i32)?;
    ops::i32_store8(vm, 0, l24, 18u32, 67i32)?;
    ops::i32_store8(vm, 0, l24, 19u32, 69i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l26, 16u32, 7307216977846813742i64)?;
    ops::i32_store8(vm, 0, l26, 24u32, 101i32)?;
    ops::i32_store8(vm, 0, l26, 25u32, 116i32)?;
    ops::i32_store8(vm, 0, l26, 26u32, 115i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l28, 16u32, 8243124573944628270i64)?;
    ops::i32_store8(vm, 0, l28, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l28, 25u32, 105i32)?;
    ops::i32_store8(vm, 0, l28, 26u32, 111i32)?;
    ops::i32_store8(vm, 0, l28, 27u32, 110i32)?;
    ops::i32_store8(vm, 0, l28, 28u32, 115i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l23)?;
    ops::i32_store(vm, 0, l30, 20u32, l25)?;
    ops::i32_store(vm, 0, l30, 24u32, l27)?;
    ops::i32_store(vm, 0, l30, 28u32, l29)?;
    l31 = l30;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
    l33 = s_i32_0;
    l34 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l34, l33) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
            l35 = s_i32_0;
            'blk_8: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l2, l1, l35, host)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                'blk_9: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l37 = l36;
                        return Ok(l37);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l36, 5u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l38 = l2;
                        l39 = 1i32;
                        l40 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                        ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                        l42 = l41;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l43 = s_i32_0;
                        ops::i32_store(vm, 0, l43, 0u32, l38)?;
                        ops::i32_store8(vm, 0, l43, 4u32, l39)?;
                        ops::i32_store8(vm, 0, l43, 5u32, l40)?;
                        ops::i32_store(vm, 0, l43, 8u32, l42)?;
                        l44 = l43;
                        return Ok(l44);
                    } else {
                    }
                }
            }
            l34 = ops::i32_add(l34, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l45 = l2;
    l46 = 1i32;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l45)?;
    ops::i32_store8(vm, 0, l50, 4u32, l46)?;
    ops::i32_store8(vm, 0, l50, 5u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_30d1c4968c09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l114: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    l4 = l0;
                    l5 = 1i32;
                    l6 = 2i32;
                    l7 = 65533i64;
                    l8 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    l10 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 16u32, l10)?;
                    l12 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, l4)?;
                    ops::i32_store8(vm, 0, l13, 4u32, l5)?;
                    ops::i32_store8(vm, 0, l13, 5u32, l6)?;
                    ops::i32_store(vm, 0, l13, 8u32, l12)?;
                    l14 = l13;
                    return Ok(l14);
                } else {
                    l15 = l0;
                    l16 = 1i32;
                    l17 = 0i32;
                    l18 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l19, 16u32, l18)?;
                    l20 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l15)?;
                    ops::i32_store8(vm, 0, l21, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l21, 5u32, l17)?;
                    ops::i32_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    return Ok(l22);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l3, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l24 = s_i32_0;
            l25 = l0;
            l26 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 4u32, l26)?;
            ops::i32_store8(vm, 0, l29, 5u32, l27)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    'blk_5: {
        if ops::i64_ge_u(l2, 8i64) != 0 {
            l31 = l0;
            l32 = 0i32;
            l33 = 2i32;
            l34 = 65533i64;
            l35 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 16u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l31)?;
            ops::i32_store8(vm, 0, l40, 4u32, l32)?;
            ops::i32_store8(vm, 0, l40, 5u32, l33)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(l41);
        } else {
        }
    }
    l42 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l1, host)?;
    l43 = s_i32_0;
    l44 = l42;
    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l46 = s_i32_0;
    vm.memory_copy(0, 0, l46, l44, 8i32, host)?;
    ops::i32_store(vm, 0, l46, 0u32, l45)?;
    l42 = l46;
    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l47 = 0i32;
            l49 = 0i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l48 = l51;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l54 = s_i32_0;
            l55 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l55, l54) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l53, ops::i32_mul(l55, 4i32)), 0u32)?;
                    l56 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l56, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                'blk_11: {
                                    if ops::i32_eqz(l47) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l56, l48, host)?;
                                    }
                                }
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        l47 = 1i32;
                                        l48 = l56;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l55 = ops::i32_add(l55, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_13: {
                if l47 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l48, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l58, 16u32, l57)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 0i32, l59, host)?;
                    l42 = s_i32_0;
                    l60 = l42;
                    l61 = 1i32;
                    l62 = 0i32;
                    l63 = l59;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l60)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l61)?;
                    ops::i32_store8(vm, 0, l64, 5u32, l62)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    return Ok(l65);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i64_ret_i32(vm, c_map, 11usize, l42, s_i32_1, s_i32_2, 0i32, l2, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l66, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 0i32, s_i32_3, host)?;
                    l42 = s_i32_0;
                    l67 = l42;
                    l68 = 1i32;
                    l69 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l67)?;
                    ops::i32_store8(vm, 0, l71, 4u32, l68)?;
                    ops::i32_store8(vm, 0, l71, 5u32, l69)?;
                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i64_ret_i32(vm, c_map, 11usize, l42, s_i32_1, s_i32_2, 1i32, l2, host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l73, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 0i32, s_i32_3, host)?;
                    l42 = s_i32_0;
                    l74 = l42;
                    l75 = 1i32;
                    l76 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
                    l77 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l74)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l75)?;
                    ops::i32_store8(vm, 0, l78, 5u32, l76)?;
                    ops::i32_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    return Ok(l79);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i64_ret_i32(vm, c_map, 11usize, l42, s_i32_1, s_i32_2, 0i32, l2, host)?;
            l80 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l80, 4u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l80, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 0i32, s_i32_3, host)?;
                    l42 = s_i32_0;
                    l81 = l42;
                    l82 = 1i32;
                    l83 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l80, 8u32)?;
                    l84 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, l81)?;
                    ops::i32_store8(vm, 0, l85, 4u32, l82)?;
                    ops::i32_store8(vm, 0, l85, 5u32, l83)?;
                    ops::i32_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    return Ok(l86);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i64_ret_i32(vm, c_map, 11usize, l42, s_i32_1, s_i32_2, 0i32, l2, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
            l42 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 4u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l87, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 0i32, s_i32_3, host)?;
                    l42 = s_i32_0;
                    l88 = l42;
                    l89 = 1i32;
                    l90 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l87, 8u32)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, l88)?;
                    ops::i32_store8(vm, 0, l92, 4u32, l89)?;
                    ops::i32_store8(vm, 0, l92, 5u32, l90)?;
                    ops::i32_store(vm, 0, l92, 8u32, l91)?;
                    l93 = l92;
                    return Ok(l93);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l94 = s_i32_3;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 3i32, l94, host)?;
                    l42 = s_i32_0;
                    l95 = l42;
                    l96 = 1i32;
                    l97 = 3i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                    l99 = l98;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l100, 4u32, l96)?;
                    ops::i32_store8(vm, 0, l100, 5u32, l97)?;
                    ops::i32_store(vm, 0, l100, 8u32, l99)?;
                    l101 = l100;
                    return Ok(l101);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l1, host)?;
            l102 = s_i32_0;
            l103 = l42;
            s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
            l104 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l105 = s_i32_0;
            vm.memory_copy(0, 0, l105, l103, 8i32, host)?;
            ops::i32_store(vm, 0, l105, 0u32, l104)?;
            l42 = l105;
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l102, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l106 = s_i32_3;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 1i32, l106, host)?;
                    l42 = s_i32_0;
                    l107 = l42;
                    l108 = 1i32;
                    l109 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, l107)?;
                    ops::i32_store8(vm, 0, l112, 4u32, l108)?;
                    ops::i32_store8(vm, 0, l112, 5u32, l109)?;
                    ops::i32_store(vm, 0, l112, 8u32, l111)?;
                    l113 = l112;
                    return Ok(l113);
                } else {
                }
            }
        } else {
        }
    }
    l114 = 65533i64;
    l115 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i64_store(vm, 0, l116, 0u32, l114)?;
    ops::i64_store(vm, 0, l116, 8u32, l115)?;
    l117 = l116;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l118, 16u32, l117)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l42, l3, 2i32, l119, host)?;
    l42 = s_i32_0;
    l120 = l42;
    l121 = 1i32;
    l122 = 2i32;
    l123 = l119;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, l120)?;
    ops::i32_store8(vm, 0, l124, 4u32, l121)?;
    ops::i32_store8(vm, 0, l124, 5u32, l122)?;
    ops::i32_store(vm, 0, l124, 8u32, l123)?;
    l125 = l124;
    return Ok(l125);
    }

    #[inline(never)]
    pub fn f_1ed7bf238785(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, 0i64, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_lt_u(l3, l2) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l3, l6, host)?;
            l7 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, s_i32_1, host)?;
            l8 = s_i32_0;
            'blk_2: {
                if ops::i32_eqz(l8) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l7, s_i32_2, host)?;
                    l9 = s_i32_0;
                    l10 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l12 = s_i32_0;
                    vm.memory_copy(0, 0, l12, l10, 8i32, host)?;
                    ops::i32_store(vm, 0, l12, 0u32, l11)?;
                    l1 = l12;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 5u32)?;
                            l8 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_5: {
                if l8 != 0 {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_sub(l2, l3), host)?;
                    l13 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l13, s_i32_1, host)?;
                    l14 = l0;
                    l15 = ops::i64_add(l3, 1i64);
                    l16 = l2;
                    'blk_6: {
                        if ops::i64_le_u(l15, l16) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l16, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l17 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l14, l15, l16, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                            s_i32_0 = l19;
                        } else {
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
                            s_i32_0 = l23;
                        }
                    }
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                            l25 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l13, l25, host)?;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l13, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                    'blk_9: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l27 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                            l3 = ops::i64_add(l3, s_i64_1);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                            'blk_10: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                                    l28 = s_i32_0;
                                }
                            }
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_sub(l2, l3), host)?;
    l29 = s_i32_0;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l3, l2) != 0 {
                    break 'blk_11;
                } else {
                }
            }
            l30 = 1114112i64;
            l31 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_2;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l3, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l33, host)?;
            l34 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l34, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l34, s_i32_1);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l35 = ops::i64_add(l3, 1i64);
                    'blk_16: {
                        if ops::i64_ge_u(l35, l2) != 0 {
                            l36 = 65533i64;
                            l37 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l38 = s_i32_1;
                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l29, l38, host)?;
                            l3 = l2;
                            continue 'blk_12;
                        } else {
                        }
                    }
                    l39 = 1114112i64;
                    l40 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l41 = s_i32_2;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l35, l41, host)?;
                    l42 = s_i32_0;
                    l43 = l42;
                    l44 = ops::i64_add(l35, 1i64);
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                    'blk_17: {
                        if ops::i32_eq(l34, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l42, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l45 = ops::i64_add(l3, 2i64);
                            'blk_19: {
                                if ops::i64_lt_u(l45, l2) != 0 {
                                    l46 = 1114112i64;
                                    l47 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l48 = s_i32_2;
                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l45, l48, host)?;
                                    l43 = s_i32_0;
                                    l44 = ops::i64_add(l45, 1i64);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 16usize, l1, l43, 0i64, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l49, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                    l3 = l44;
                    continue 'blk_12;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
            'blk_20: {
                if ops::i32_eq(l34, s_i32_1) != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 2322294380849947995i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l50, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                    l51 = ops::i64_add(l3, 1i64);
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l51, l2)) != 0 {
                                break 'blk_21;
                            }
                            l52 = 1114112i64;
                            l53 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l54 = s_i32_2;
                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l51, l54, host)?;
                            l55 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l55, host)?;
                            l56 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            'blk_23: {
                                if ops::i32_eq(l56, s_i32_1) != 0 {
                                    l51 = ops::i64_add(l51, 1i64);
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l57 = l55;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            'blk_24: {
                                if ops::i32_eq(l56, s_i32_1) != 0 {
                                    l58 = ops::i64_add(l51, 1i64);
                                    'blk_25: {
                                        if ops::i64_lt_u(l58, l2) != 0 {
                                            l59 = 1114112i64;
                                            l60 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l61 = s_i32_2;
                                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l58, l61, host)?;
                                            l57 = s_i32_0;
                                            l51 = ops::i64_add(l58, 1i64);
                                        } else {
                                            l51 = l2;
                                        }
                                    }
                                } else {
                                    l51 = ops::i64_add(l51, 1i64);
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 16usize, l1, l57, 0i64, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                            l1 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l62, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                    l63 = s_i32_1;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l63, 16u32, 93i32)?;
                    ops::i32_store8(vm, 0, l63, 17u32, 10i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l63, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                    l3 = l51;
                    continue 'blk_12;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 16usize, l1, l33, 0i64, host)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 5u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, 3i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    l65 = ops::i64_add(l3, 1i64);
                    'blk_27: {
                        if ops::i64_lt_u(l65, l2) != 0 {
                            l66 = 1114112i64;
                            l67 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l68 = s_i32_2;
                            ops::i64_store(vm, 0, l68, 0u32, l66)?;
                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l65, l68, host)?;
                            l69 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l69, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
                                    l70 = s_i32_2;
                                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                    ops::i32_store(vm, 0, l70, 4u32, 7i32)?;
                                    ops::i32_store(vm, 0, l70, 8u32, 7i32)?;
                                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l70, 16u32, 46i32)?;
                                    ops::i32_store8(vm, 0, l70, 17u32, 67i32)?;
                                    ops::i32_store8(vm, 0, l70, 18u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l70, 19u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l70, 20u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l70, 21u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l70, 22u32, 115i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l69, l70, host)?;
                                    l71 = s_i32_0;
                                    l72 = l1;
                                    s_i32_0 = ops::i32_load(vm, 0, l71, 0u32)?;
                                    l73 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l74 = s_i32_0;
                                    vm.memory_copy(0, 0, l74, l72, 8i32, host)?;
                                    ops::i32_store(vm, 0, l74, 0u32, l73)?;
                                    l1 = l74;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l71, 4u32)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 5u32)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l65 = ops::i64_add(l65, 1i64);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l3 = l65;
                    continue 'blk_12;
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l64, 8u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l29, host)?;
    l75 = s_i32_0;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_c269d41b34c7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
    let mut l216: i64 = 0i64;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i64 = 0i64;
    let mut l231: i64 = 0i64;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i64 = 0i64;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i64 = 0i64;
    let mut l252: i64 = 0i64;
    let mut l253: i32 = 0i32;
    let mut l254: i64 = 0i64;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i64 = 0i64;
    let mut l267: i64 = 0i64;
    let mut l268: i32 = 0i32;
    let mut l269: i64 = 0i64;
    let mut l270: i64 = 0i64;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i64 = 0i64;
    let mut l280: i32 = 0i32;
    let mut l281: i64 = 0i64;
    let mut l282: i64 = 0i64;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i64 = 0i64;
    let mut l291: i64 = 0i64;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
    let mut l295: i32 = 0i32;
    let mut l296: i64 = 0i64;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i64 = 0i64;
    let mut l301: i32 = 0i32;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i64 = 0i64;
    let mut l306: i64 = 0i64;
    let mut l307: i32 = 0i32;
    let mut l308: i64 = 0i64;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i64 = 0i64;
    let mut l312: i64 = 0i64;
    let mut l313: i32 = 0i32;
    let mut l314: i64 = 0i64;
    let mut l315: i64 = 0i64;
    let mut l316: i32 = 0i32;
    let mut l317: i64 = 0i64;
    let mut l318: i64 = 0i64;
    let mut l319: i32 = 0i32;
    let mut l320: i64 = 0i64;
    let mut l321: i64 = 0i64;
    let mut l322: i32 = 0i32;
    let mut l323: i64 = 0i64;
    let mut l324: i64 = 0i64;
    let mut l325: i32 = 0i32;
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i64 = 0i64;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i64 = 0i64;
    let mut l336: i64 = 0i64;
    let mut l337: i32 = 0i32;
    let mut l338: i64 = 0i64;
    let mut l339: i64 = 0i64;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i64 = 0i64;
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i64 = 0i64;
    let mut l348: i64 = 0i64;
    let mut l349: i32 = 0i32;
    let mut l350: i64 = 0i64;
    let mut l351: i64 = 0i64;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
    let mut l357: i64 = 0i64;
    let mut l358: i32 = 0i32;
    let mut l359: i64 = 0i64;
    let mut l360: i64 = 0i64;
    let mut l361: i32 = 0i32;
    let mut l362: i64 = 0i64;
    let mut l363: i64 = 0i64;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i64 = 0i64;
    let mut l369: i64 = 0i64;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i32 = 0i32;
    let mut l377: i64 = 0i64;
    let mut l378: i64 = 0i64;
    let mut l379: i32 = 0i32;
    let mut l380: i64 = 0i64;
    let mut l381: i64 = 0i64;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i64 = 0i64;
    let mut l385: i32 = 0i32;
    let mut l386: i64 = 0i64;
    let mut l387: i64 = 0i64;
    let mut l388: i32 = 0i32;
    let mut l389: i64 = 0i64;
    let mut l390: i64 = 0i64;
    let mut l391: i32 = 0i32;
    let mut l392: i64 = 0i64;
    let mut l393: i64 = 0i64;
    let mut l394: i32 = 0i32;
    let mut l395: i64 = 0i64;
    let mut l396: i64 = 0i64;
    let mut l397: i32 = 0i32;
    let mut l398: i64 = 0i64;
    let mut l399: i64 = 0i64;
    let mut l400: i32 = 0i32;
    let mut l401: i64 = 0i64;
    let mut l402: i64 = 0i64;
    let mut l403: i32 = 0i32;
    let mut l404: i64 = 0i64;
    let mut l405: i64 = 0i64;
    let mut l406: i32 = 0i32;
    let mut l407: i64 = 0i64;
    let mut l408: i64 = 0i64;
    let mut l409: i32 = 0i32;
    let mut l410: i64 = 0i64;
    let mut l411: i64 = 0i64;
    let mut l412: i32 = 0i32;
    let mut l413: i64 = 0i64;
    let mut l414: i64 = 0i64;
    let mut l415: i32 = 0i32;
    let mut l416: i64 = 0i64;
    let mut l417: i64 = 0i64;
    let mut l418: i32 = 0i32;
    let mut l419: i64 = 0i64;
    let mut l420: i64 = 0i64;
    let mut l421: i32 = 0i32;
    let mut l422: i64 = 0i64;
    let mut l423: i64 = 0i64;
    let mut l424: i32 = 0i32;
    let mut l425: i64 = 0i64;
    let mut l426: i64 = 0i64;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
    let mut l429: i64 = 0i64;
    let mut l430: i32 = 0i32;
    let mut l431: i64 = 0i64;
    let mut l432: i64 = 0i64;
    let mut l433: i32 = 0i32;
    let mut l434: i64 = 0i64;
    let mut l435: i64 = 0i64;
    let mut l436: i32 = 0i32;
    let mut l437: i64 = 0i64;
    let mut l438: i64 = 0i64;
    let mut l439: i32 = 0i32;
    let mut l440: i64 = 0i64;
    let mut l441: i64 = 0i64;
    let mut l442: i32 = 0i32;
    let mut l443: i64 = 0i64;
    let mut l444: i64 = 0i64;
    let mut l445: i32 = 0i32;
    let mut l446: i64 = 0i64;
    let mut l447: i64 = 0i64;
    let mut l448: i32 = 0i32;
    let mut l449: i64 = 0i64;
    let mut l450: i64 = 0i64;
    let mut l451: i32 = 0i32;
    let mut l452: i64 = 0i64;
    let mut l453: i64 = 0i64;
    let mut l454: i32 = 0i32;
    let mut l455: i64 = 0i64;
    let mut l456: i64 = 0i64;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
    let mut l462: i64 = 0i64;
    let mut l463: i32 = 0i32;
    let mut l464: i64 = 0i64;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i64 = 0i64;
    let mut l468: i64 = 0i64;
    let mut l469: i32 = 0i32;
    let mut l470: i64 = 0i64;
    let mut l471: i64 = 0i64;
    let mut l472: i32 = 0i32;
    let mut l473: i64 = 0i64;
    let mut l474: i64 = 0i64;
    let mut l475: i32 = 0i32;
    let mut l476: i64 = 0i64;
    let mut l477: i64 = 0i64;
    let mut l478: i32 = 0i32;
    let mut l479: i64 = 0i64;
    let mut l480: i64 = 0i64;
    let mut l481: i32 = 0i32;
    let mut l482: i64 = 0i64;
    let mut l483: i64 = 0i64;
    let mut l484: i32 = 0i32;
    let mut l485: i64 = 0i64;
    let mut l486: i64 = 0i64;
    let mut l487: i32 = 0i32;
    let mut l488: i64 = 0i64;
    let mut l489: i64 = 0i64;
    let mut l490: i32 = 0i32;
    let mut l491: i64 = 0i64;
    let mut l492: i64 = 0i64;
    let mut l493: i32 = 0i32;
    let mut l494: i64 = 0i64;
    let mut l495: i64 = 0i64;
    let mut l496: i32 = 0i32;
    let mut l497: i64 = 0i64;
    let mut l498: i64 = 0i64;
    let mut l499: i32 = 0i32;
    let mut l500: i64 = 0i64;
    let mut l501: i64 = 0i64;
    let mut l502: i32 = 0i32;
    let mut l503: i64 = 0i64;
    let mut l504: i64 = 0i64;
    let mut l505: i32 = 0i32;
    let mut l506: i64 = 0i64;
    let mut l507: i64 = 0i64;
    let mut l508: i32 = 0i32;
    let mut l509: i64 = 0i64;
    let mut l510: i64 = 0i64;
    let mut l511: i32 = 0i32;
    let mut l512: i64 = 0i64;
    let mut l513: i64 = 0i64;
    let mut l514: i32 = 0i32;
    let mut l515: i64 = 0i64;
    let mut l516: i64 = 0i64;
    let mut l517: i32 = 0i32;
    let mut l518: i64 = 0i64;
    let mut l519: i64 = 0i64;
    let mut l520: i32 = 0i32;
    let mut l521: i64 = 0i64;
    let mut l522: i64 = 0i64;
    let mut l523: i32 = 0i32;
    let mut l524: i64 = 0i64;
    let mut l525: i64 = 0i64;
    let mut l526: i32 = 0i32;
    let mut l527: i64 = 0i64;
    let mut l528: i64 = 0i64;
    let mut l529: i32 = 0i32;
    let mut l530: i64 = 0i64;
    let mut l531: i64 = 0i64;
    let mut l532: i32 = 0i32;
    let mut l533: i64 = 0i64;
    let mut l534: i64 = 0i64;
    let mut l535: i32 = 0i32;
    let mut l536: i64 = 0i64;
    let mut l537: i64 = 0i64;
    let mut l538: i32 = 0i32;
    let mut l539: i64 = 0i64;
    let mut l540: i64 = 0i64;
    let mut l541: i32 = 0i32;
    let mut l542: i64 = 0i64;
    let mut l543: i64 = 0i64;
    let mut l544: i32 = 0i32;
    let mut l545: i64 = 0i64;
    let mut l546: i64 = 0i64;
    let mut l547: i32 = 0i32;
    let mut l548: i64 = 0i64;
    let mut l549: i64 = 0i64;
    let mut l550: i32 = 0i32;
    let mut l551: i64 = 0i64;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i64 = 0i64;
    let mut l555: i64 = 0i64;
    let mut l556: i32 = 0i32;
    let mut l557: i64 = 0i64;
    let mut l558: i64 = 0i64;
    let mut l559: i32 = 0i32;
    let mut l560: i64 = 0i64;
    let mut l561: i64 = 0i64;
    let mut l562: i32 = 0i32;
    let mut l563: i64 = 0i64;
    let mut l564: i64 = 0i64;
    let mut l565: i32 = 0i32;
    let mut l566: i64 = 0i64;
    let mut l567: i64 = 0i64;
    let mut l568: i32 = 0i32;
    let mut l569: i64 = 0i64;
    let mut l570: i64 = 0i64;
    let mut l571: i32 = 0i32;
    let mut l572: i64 = 0i64;
    let mut l573: i64 = 0i64;
    let mut l574: i32 = 0i32;
    let mut l575: i64 = 0i64;
    let mut l576: i64 = 0i64;
    let mut l577: i32 = 0i32;
    let mut l578: i64 = 0i64;
    let mut l579: i64 = 0i64;
    let mut l580: i32 = 0i32;
    let mut l581: i64 = 0i64;
    let mut l582: i64 = 0i64;
    let mut l583: i32 = 0i32;
    let mut l584: i64 = 0i64;
    let mut l585: i64 = 0i64;
    let mut l586: i32 = 0i32;
    let mut l587: i64 = 0i64;
    let mut l588: i64 = 0i64;
    let mut l589: i32 = 0i32;
    let mut l590: i64 = 0i64;
    let mut l591: i64 = 0i64;
    let mut l592: i32 = 0i32;
    let mut l593: i64 = 0i64;
    let mut l594: i64 = 0i64;
    let mut l595: i32 = 0i32;
    let mut l596: i64 = 0i64;
    let mut l597: i64 = 0i64;
    let mut l598: i32 = 0i32;
    let mut l599: i64 = 0i64;
    let mut l600: i64 = 0i64;
    let mut l601: i32 = 0i32;
    let mut l602: i64 = 0i64;
    let mut l603: i64 = 0i64;
    let mut l604: i32 = 0i32;
    let mut l605: i64 = 0i64;
    let mut l606: i64 = 0i64;
    let mut l607: i32 = 0i32;
    let mut l608: i64 = 0i64;
    let mut l609: i64 = 0i64;
    let mut l610: i32 = 0i32;
    let mut l611: i64 = 0i64;
    let mut l612: i64 = 0i64;
    let mut l613: i32 = 0i32;
    let mut l614: i64 = 0i64;
    let mut l615: i64 = 0i64;
    let mut l616: i32 = 0i32;
    let mut l617: i64 = 0i64;
    let mut l618: i64 = 0i64;
    let mut l619: i32 = 0i32;
    let mut l620: i64 = 0i64;
    let mut l621: i64 = 0i64;
    let mut l622: i32 = 0i32;
    let mut l623: i64 = 0i64;
    let mut l624: i64 = 0i64;
    let mut l625: i32 = 0i32;
    let mut l626: i64 = 0i64;
    let mut l627: i64 = 0i64;
    let mut l628: i32 = 0i32;
    let mut l629: i64 = 0i64;
    let mut l630: i64 = 0i64;
    let mut l631: i32 = 0i32;
    let mut l632: i64 = 0i64;
    let mut l633: i64 = 0i64;
    let mut l634: i32 = 0i32;
    let mut l635: i64 = 0i64;
    let mut l636: i64 = 0i64;
    let mut l637: i32 = 0i32;
    let mut l638: i64 = 0i64;
    let mut l639: i64 = 0i64;
    let mut l640: i32 = 0i32;
    let mut l641: i64 = 0i64;
    let mut l642: i64 = 0i64;
    let mut l643: i32 = 0i32;
    let mut l644: i64 = 0i64;
    let mut l645: i64 = 0i64;
    let mut l646: i32 = 0i32;
    let mut l647: i64 = 0i64;
    let mut l648: i64 = 0i64;
    let mut l649: i32 = 0i32;
    let mut l650: i64 = 0i64;
    let mut l651: i64 = 0i64;
    let mut l652: i32 = 0i32;
    let mut l653: i64 = 0i64;
    let mut l654: i64 = 0i64;
    let mut l655: i32 = 0i32;
    let mut l656: i64 = 0i64;
    let mut l657: i64 = 0i64;
    let mut l658: i32 = 0i32;
    let mut l659: i64 = 0i64;
    let mut l660: i64 = 0i64;
    let mut l661: i32 = 0i32;
    let mut l662: i64 = 0i64;
    let mut l663: i64 = 0i64;
    let mut l664: i32 = 0i32;
    let mut l665: i64 = 0i64;
    let mut l666: i64 = 0i64;
    let mut l667: i32 = 0i32;
    let mut l668: i64 = 0i64;
    let mut l669: i64 = 0i64;
    let mut l670: i32 = 0i32;
    let mut l671: i64 = 0i64;
    let mut l672: i64 = 0i64;
    let mut l673: i32 = 0i32;
    let mut l674: i64 = 0i64;
    let mut l675: i64 = 0i64;
    let mut l676: i32 = 0i32;
    let mut l677: i64 = 0i64;
    let mut l678: i64 = 0i64;
    let mut l679: i32 = 0i32;
    let mut l680: i64 = 0i64;
    let mut l681: i64 = 0i64;
    let mut l682: i32 = 0i32;
    let mut l683: i64 = 0i64;
    let mut l684: i64 = 0i64;
    let mut l685: i32 = 0i32;
    let mut l686: i64 = 0i64;
    let mut l687: i64 = 0i64;
    let mut l688: i32 = 0i32;
    let mut l689: i64 = 0i64;
    let mut l690: i64 = 0i64;
    let mut l691: i32 = 0i32;
    let mut l692: i64 = 0i64;
    let mut l693: i64 = 0i64;
    let mut l694: i32 = 0i32;
    let mut l695: i64 = 0i64;
    let mut l696: i64 = 0i64;
    let mut l697: i32 = 0i32;
    let mut l698: i64 = 0i64;
    let mut l699: i64 = 0i64;
    let mut l700: i32 = 0i32;
    let mut l701: i64 = 0i64;
    let mut l702: i64 = 0i64;
    let mut l703: i32 = 0i32;
    let mut l704: i64 = 0i64;
    let mut l705: i64 = 0i64;
    let mut l706: i32 = 0i32;
    let mut l707: i64 = 0i64;
    let mut l708: i64 = 0i64;
    let mut l709: i32 = 0i32;
    let mut l710: i64 = 0i64;
    let mut l711: i64 = 0i64;
    let mut l712: i32 = 0i32;
    let mut l713: i64 = 0i64;
    let mut l714: i64 = 0i64;
    let mut l715: i32 = 0i32;
    let mut l716: i64 = 0i64;
    let mut l717: i64 = 0i64;
    let mut l718: i32 = 0i32;
    let mut l719: i64 = 0i64;
    let mut l720: i64 = 0i64;
    let mut l721: i32 = 0i32;
    let mut l722: i64 = 0i64;
    let mut l723: i64 = 0i64;
    let mut l724: i32 = 0i32;
    let mut l725: i64 = 0i64;
    let mut l726: i64 = 0i64;
    let mut l727: i32 = 0i32;
    let mut l728: i64 = 0i64;
    let mut l729: i64 = 0i64;
    let mut l730: i32 = 0i32;
    let mut l731: i64 = 0i64;
    let mut l732: i64 = 0i64;
    let mut l733: i32 = 0i32;
    let mut l734: i64 = 0i64;
    let mut l735: i64 = 0i64;
    let mut l736: i32 = 0i32;
    let mut l737: i64 = 0i64;
    let mut l738: i64 = 0i64;
    let mut l739: i32 = 0i32;
    let mut l740: i64 = 0i64;
    let mut l741: i64 = 0i64;
    let mut l742: i32 = 0i32;
    let mut l743: i64 = 0i64;
    let mut l744: i64 = 0i64;
    let mut l745: i32 = 0i32;
    let mut l746: i64 = 0i64;
    let mut l747: i64 = 0i64;
    let mut l748: i32 = 0i32;
    let mut l749: i64 = 0i64;
    let mut l750: i64 = 0i64;
    let mut l751: i32 = 0i32;
    let mut l752: i64 = 0i64;
    let mut l753: i64 = 0i64;
    let mut l754: i32 = 0i32;
    let mut l755: i64 = 0i64;
    let mut l756: i64 = 0i64;
    let mut l757: i32 = 0i32;
    let mut l758: i64 = 0i64;
    let mut l759: i64 = 0i64;
    let mut l760: i32 = 0i32;
    let mut l761: i64 = 0i64;
    let mut l762: i64 = 0i64;
    let mut l763: i32 = 0i32;
    let mut l764: i64 = 0i64;
    let mut l765: i64 = 0i64;
    let mut l766: i32 = 0i32;
    let mut l767: i64 = 0i64;
    let mut l768: i64 = 0i64;
    let mut l769: i32 = 0i32;
    let mut l770: i64 = 0i64;
    let mut l771: i64 = 0i64;
    let mut l772: i32 = 0i32;
    let mut l773: i64 = 0i64;
    let mut l774: i64 = 0i64;
    let mut l775: i32 = 0i32;
    let mut l776: i64 = 0i64;
    let mut l777: i64 = 0i64;
    let mut l778: i32 = 0i32;
    let mut l779: i64 = 0i64;
    let mut l780: i64 = 0i64;
    let mut l781: i32 = 0i32;
    let mut l782: i64 = 0i64;
    let mut l783: i64 = 0i64;
    let mut l784: i32 = 0i32;
    let mut l785: i64 = 0i64;
    let mut l786: i64 = 0i64;
    let mut l787: i32 = 0i32;
    let mut l788: i64 = 0i64;
    let mut l789: i64 = 0i64;
    let mut l790: i32 = 0i32;
    let mut l791: i64 = 0i64;
    let mut l792: i64 = 0i64;
    let mut l793: i32 = 0i32;
    let mut l794: i64 = 0i64;
    let mut l795: i64 = 0i64;
    let mut l796: i32 = 0i32;
    let mut l797: i64 = 0i64;
    let mut l798: i64 = 0i64;
    let mut l799: i32 = 0i32;
    let mut l800: i64 = 0i64;
    let mut l801: i64 = 0i64;
    let mut l802: i32 = 0i32;
    let mut l803: i64 = 0i64;
    let mut l804: i64 = 0i64;
    let mut l805: i32 = 0i32;
    let mut l806: i64 = 0i64;
    let mut l807: i64 = 0i64;
    let mut l808: i32 = 0i32;
    let mut l809: i64 = 0i64;
    let mut l810: i64 = 0i64;
    let mut l811: i32 = 0i32;
    let mut l812: i64 = 0i64;
    let mut l813: i64 = 0i64;
    let mut l814: i32 = 0i32;
    let mut l815: i64 = 0i64;
    let mut l816: i64 = 0i64;
    let mut l817: i32 = 0i32;
    let mut l818: i64 = 0i64;
    let mut l819: i64 = 0i64;
    let mut l820: i32 = 0i32;
    let mut l821: i64 = 0i64;
    let mut l822: i64 = 0i64;
    let mut l823: i32 = 0i32;
    let mut l824: i64 = 0i64;
    let mut l825: i64 = 0i64;
    let mut l826: i32 = 0i32;
    let mut l827: i64 = 0i64;
    let mut l828: i64 = 0i64;
    let mut l829: i32 = 0i32;
    let mut l830: i64 = 0i64;
    let mut l831: i64 = 0i64;
    let mut l832: i32 = 0i32;
    let mut l833: i64 = 0i64;
    let mut l834: i64 = 0i64;
    let mut l835: i32 = 0i32;
    let mut l836: i64 = 0i64;
    let mut l837: i64 = 0i64;
    let mut l838: i32 = 0i32;
    let mut l839: i64 = 0i64;
    let mut l840: i64 = 0i64;
    let mut l841: i32 = 0i32;
    let mut l842: i64 = 0i64;
    let mut l843: i64 = 0i64;
    let mut l844: i32 = 0i32;
    let mut l845: i64 = 0i64;
    let mut l846: i64 = 0i64;
    let mut l847: i32 = 0i32;
    let mut l848: i64 = 0i64;
    let mut l849: i64 = 0i64;
    let mut l850: i32 = 0i32;
    let mut l851: i64 = 0i64;
    let mut l852: i64 = 0i64;
    let mut l853: i32 = 0i32;
    let mut l854: i64 = 0i64;
    let mut l855: i64 = 0i64;
    let mut l856: i32 = 0i32;
    let mut l857: i64 = 0i64;
    let mut l858: i64 = 0i64;
    let mut l859: i32 = 0i32;
    let mut l860: i64 = 0i64;
    let mut l861: i64 = 0i64;
    let mut l862: i32 = 0i32;
    let mut l863: i64 = 0i64;
    let mut l864: i64 = 0i64;
    let mut l865: i32 = 0i32;
    let mut l866: i64 = 0i64;
    let mut l867: i64 = 0i64;
    let mut l868: i32 = 0i32;
    let mut l869: i64 = 0i64;
    let mut l870: i64 = 0i64;
    let mut l871: i32 = 0i32;
    let mut l872: i64 = 0i64;
    let mut l873: i64 = 0i64;
    let mut l874: i32 = 0i32;
    let mut l875: i64 = 0i64;
    let mut l876: i64 = 0i64;
    let mut l877: i32 = 0i32;
    let mut l878: i64 = 0i64;
    let mut l879: i64 = 0i64;
    let mut l880: i32 = 0i32;
    let mut l881: i64 = 0i64;
    let mut l882: i64 = 0i64;
    let mut l883: i32 = 0i32;
    let mut l884: i64 = 0i64;
    let mut l885: i64 = 0i64;
    let mut l886: i32 = 0i32;
    let mut l887: i64 = 0i64;
    let mut l888: i64 = 0i64;
    let mut l889: i32 = 0i32;
    let mut l890: i64 = 0i64;
    let mut l891: i64 = 0i64;
    let mut l892: i32 = 0i32;
    let mut l893: i64 = 0i64;
    let mut l894: i64 = 0i64;
    let mut l895: i32 = 0i32;
    let mut l896: i64 = 0i64;
    let mut l897: i64 = 0i64;
    let mut l898: i32 = 0i32;
    let mut l899: i64 = 0i64;
    let mut l900: i64 = 0i64;
    let mut l901: i32 = 0i32;
    let mut l902: i64 = 0i64;
    let mut l903: i64 = 0i64;
    let mut l904: i32 = 0i32;
    let mut l905: i64 = 0i64;
    let mut l906: i64 = 0i64;
    let mut l907: i32 = 0i32;
    let mut l908: i64 = 0i64;
    let mut l909: i64 = 0i64;
    let mut l910: i32 = 0i32;
    let mut l911: i64 = 0i64;
    let mut l912: i64 = 0i64;
    let mut l913: i32 = 0i32;
    let mut l914: i64 = 0i64;
    let mut l915: i64 = 0i64;
    let mut l916: i32 = 0i32;
    let mut l917: i64 = 0i64;
    let mut l918: i64 = 0i64;
    let mut l919: i32 = 0i32;
    let mut l920: i64 = 0i64;
    let mut l921: i64 = 0i64;
    let mut l922: i32 = 0i32;
    let mut l923: i64 = 0i64;
    let mut l924: i64 = 0i64;
    let mut l925: i32 = 0i32;
    let mut l926: i64 = 0i64;
    let mut l927: i64 = 0i64;
    let mut l928: i32 = 0i32;
    let mut l929: i64 = 0i64;
    let mut l930: i64 = 0i64;
    let mut l931: i32 = 0i32;
    let mut l932: i64 = 0i64;
    let mut l933: i64 = 0i64;
    let mut l934: i32 = 0i32;
    let mut l935: i64 = 0i64;
    let mut l936: i64 = 0i64;
    let mut l937: i32 = 0i32;
    let mut l938: i64 = 0i64;
    let mut l939: i64 = 0i64;
    let mut l940: i32 = 0i32;
    let mut l941: i64 = 0i64;
    let mut l942: i64 = 0i64;
    let mut l943: i32 = 0i32;
    let mut l944: i64 = 0i64;
    let mut l945: i64 = 0i64;
    let mut l946: i32 = 0i32;
    let mut l947: i64 = 0i64;
    let mut l948: i64 = 0i64;
    let mut l949: i32 = 0i32;
    let mut l950: i64 = 0i64;
    let mut l951: i64 = 0i64;
    let mut l952: i32 = 0i32;
    let mut l953: i64 = 0i64;
    let mut l954: i64 = 0i64;
    let mut l955: i32 = 0i32;
    let mut l956: i64 = 0i64;
    let mut l957: i64 = 0i64;
    let mut l958: i32 = 0i32;
    let mut l959: i64 = 0i64;
    let mut l960: i64 = 0i64;
    let mut l961: i32 = 0i32;
    let mut l962: i64 = 0i64;
    let mut l963: i64 = 0i64;
    let mut l964: i32 = 0i32;
    let mut l965: i64 = 0i64;
    let mut l966: i64 = 0i64;
    let mut l967: i32 = 0i32;
    let mut l968: i64 = 0i64;
    let mut l969: i64 = 0i64;
    let mut l970: i32 = 0i32;
    let mut l971: i64 = 0i64;
    let mut l972: i64 = 0i64;
    let mut l973: i32 = 0i32;
    let mut l974: i64 = 0i64;
    let mut l975: i64 = 0i64;
    let mut l976: i32 = 0i32;
    let mut l977: i64 = 0i64;
    let mut l978: i64 = 0i64;
    let mut l979: i32 = 0i32;
    let mut l980: i64 = 0i64;
    let mut l981: i64 = 0i64;
    let mut l982: i32 = 0i32;
    let mut l983: i64 = 0i64;
    let mut l984: i64 = 0i64;
    let mut l985: i32 = 0i32;
    let mut l986: i64 = 0i64;
    let mut l987: i64 = 0i64;
    let mut l988: i32 = 0i32;
    let mut l989: i64 = 0i64;
    let mut l990: i64 = 0i64;
    let mut l991: i32 = 0i32;
    let mut l992: i64 = 0i64;
    let mut l993: i64 = 0i64;
    let mut l994: i32 = 0i32;
    let mut l995: i64 = 0i64;
    let mut l996: i64 = 0i64;
    let mut l997: i32 = 0i32;
    let mut l998: i64 = 0i64;
    let mut l999: i64 = 0i64;
    let mut l1000: i32 = 0i32;
    let mut l1001: i64 = 0i64;
    let mut l1002: i64 = 0i64;
    let mut l1003: i32 = 0i32;
    let mut l1004: i64 = 0i64;
    let mut l1005: i64 = 0i64;
    let mut l1006: i32 = 0i32;
    let mut l1007: i64 = 0i64;
    let mut l1008: i64 = 0i64;
    let mut l1009: i32 = 0i32;
    let mut l1010: i64 = 0i64;
    let mut l1011: i64 = 0i64;
    let mut l1012: i32 = 0i32;
    let mut l1013: i64 = 0i64;
    let mut l1014: i64 = 0i64;
    let mut l1015: i32 = 0i32;
    let mut l1016: i64 = 0i64;
    let mut l1017: i64 = 0i64;
    let mut l1018: i32 = 0i32;
    let mut l1019: i64 = 0i64;
    let mut l1020: i64 = 0i64;
    let mut l1021: i32 = 0i32;
    let mut l1022: i64 = 0i64;
    let mut l1023: i64 = 0i64;
    let mut l1024: i32 = 0i32;
    let mut l1025: i64 = 0i64;
    let mut l1026: i64 = 0i64;
    let mut l1027: i32 = 0i32;
    let mut l1028: i64 = 0i64;
    let mut l1029: i64 = 0i64;
    let mut l1030: i32 = 0i32;
    let mut l1031: i64 = 0i64;
    let mut l1032: i64 = 0i64;
    let mut l1033: i32 = 0i32;
    let mut l1034: i64 = 0i64;
    let mut l1035: i64 = 0i64;
    let mut l1036: i32 = 0i32;
    let mut l1037: i64 = 0i64;
    let mut l1038: i64 = 0i64;
    let mut l1039: i32 = 0i32;
    let mut l1040: i64 = 0i64;
    let mut l1041: i64 = 0i64;
    let mut l1042: i32 = 0i32;
    let mut l1043: i64 = 0i64;
    let mut l1044: i64 = 0i64;
    let mut l1045: i32 = 0i32;
    let mut l1046: i64 = 0i64;
    let mut l1047: i64 = 0i64;
    let mut l1048: i32 = 0i32;
    let mut l1049: i64 = 0i64;
    let mut l1050: i64 = 0i64;
    let mut l1051: i32 = 0i32;
    let mut l1052: i64 = 0i64;
    let mut l1053: i64 = 0i64;
    let mut l1054: i32 = 0i32;
    let mut l1055: i64 = 0i64;
    let mut l1056: i64 = 0i64;
    let mut l1057: i32 = 0i32;
    let mut l1058: i64 = 0i64;
    let mut l1059: i64 = 0i64;
    let mut l1060: i32 = 0i32;
    let mut l1061: i64 = 0i64;
    let mut l1062: i64 = 0i64;
    let mut l1063: i32 = 0i32;
    let mut l1064: i64 = 0i64;
    let mut l1065: i64 = 0i64;
    let mut l1066: i32 = 0i32;
    let mut l1067: i64 = 0i64;
    let mut l1068: i64 = 0i64;
    let mut l1069: i32 = 0i32;
    let mut l1070: i64 = 0i64;
    let mut l1071: i64 = 0i64;
    let mut l1072: i32 = 0i32;
    let mut l1073: i64 = 0i64;
    let mut l1074: i64 = 0i64;
    let mut l1075: i32 = 0i32;
    let mut l1076: i64 = 0i64;
    let mut l1077: i64 = 0i64;
    let mut l1078: i32 = 0i32;
    let mut l1079: i64 = 0i64;
    let mut l1080: i64 = 0i64;
    let mut l1081: i32 = 0i32;
    let mut l1082: i64 = 0i64;
    let mut l1083: i64 = 0i64;
    let mut l1084: i32 = 0i32;
    let mut l1085: i64 = 0i64;
    let mut l1086: i64 = 0i64;
    let mut l1087: i32 = 0i32;
    let mut l1088: i64 = 0i64;
    let mut l1089: i64 = 0i64;
    let mut l1090: i32 = 0i32;
    let mut l1091: i64 = 0i64;
    let mut l1092: i64 = 0i64;
    let mut l1093: i32 = 0i32;
    let mut l1094: i64 = 0i64;
    let mut l1095: i64 = 0i64;
    let mut l1096: i32 = 0i32;
    let mut l1097: i64 = 0i64;
    let mut l1098: i64 = 0i64;
    let mut l1099: i32 = 0i32;
    let mut l1100: i64 = 0i64;
    let mut l1101: i64 = 0i64;
    let mut l1102: i32 = 0i32;
    let mut l1103: i64 = 0i64;
    let mut l1104: i64 = 0i64;
    let mut l1105: i32 = 0i32;
    let mut l1106: i64 = 0i64;
    let mut l1107: i64 = 0i64;
    let mut l1108: i32 = 0i32;
    let mut l1109: i64 = 0i64;
    let mut l1110: i64 = 0i64;
    let mut l1111: i32 = 0i32;
    let mut l1112: i64 = 0i64;
    let mut l1113: i64 = 0i64;
    let mut l1114: i32 = 0i32;
    let mut l1115: i64 = 0i64;
    let mut l1116: i64 = 0i64;
    let mut l1117: i32 = 0i32;
    let mut l1118: i64 = 0i64;
    let mut l1119: i64 = 0i64;
    let mut l1120: i32 = 0i32;
    let mut l1121: i64 = 0i64;
    let mut l1122: i64 = 0i64;
    let mut l1123: i32 = 0i32;
    let mut l1124: i64 = 0i64;
    let mut l1125: i64 = 0i64;
    let mut l1126: i32 = 0i32;
    let mut l1127: i64 = 0i64;
    let mut l1128: i64 = 0i64;
    let mut l1129: i32 = 0i32;
    let mut l1130: i64 = 0i64;
    let mut l1131: i64 = 0i64;
    let mut l1132: i32 = 0i32;
    let mut l1133: i64 = 0i64;
    let mut l1134: i64 = 0i64;
    let mut l1135: i32 = 0i32;
    let mut l1136: i64 = 0i64;
    let mut l1137: i64 = 0i64;
    let mut l1138: i32 = 0i32;
    let mut l1139: i64 = 0i64;
    let mut l1140: i64 = 0i64;
    let mut l1141: i32 = 0i32;
    let mut l1142: i64 = 0i64;
    let mut l1143: i64 = 0i64;
    let mut l1144: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    vm.set_mapped_i32(g_map, 1usize, 0i32)?;
    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
    vm.set_mapped_i32(g_map, 3usize, 2i32)?;
    vm.set_mapped_i32(g_map, 4usize, 3i32)?;
    vm.set_mapped_i32(g_map, 5usize, 4i32)?;
    vm.set_mapped_i32(g_map, 6usize, 6i32)?;
    vm.set_mapped_i32(g_map, 7usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 8usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 9usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 10usize, l8)?;
    vm.set_mapped_i32(g_map, 11usize, 5i32)?;
    vm.set_mapped_i32(g_map, 12usize, 8i32)?;
    vm.set_mapped_i32(g_map, 13usize, 9i32)?;
    vm.set_mapped_i32(g_map, 14usize, 10i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 15usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 16usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 17usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 18usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 19usize, l23)?;
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    vm.set_mapped_i32(g_map, 20usize, l27)?;
    l28 = 0i32;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l28)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    vm.set_mapped_i32(g_map, 21usize, l32)?;
    l33 = 1i32;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    vm.set_mapped_i32(g_map, 22usize, l37)?;
    vm.set_mapped_i32(g_map, 23usize, -1i32)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 24usize, -1i32)?;
    l38 = 1114116i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 25usize, l40)?;
    l41 = 1114118i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 26usize, l43)?;
    l44 = 1114119i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 27usize, l46)?;
    l47 = 1114122i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 28usize, l49)?;
    l50 = 1114123i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 29usize, l52)?;
    l53 = 1114239i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 30usize, l55)?;
    l56 = 1114302i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 31usize, l58)?;
    l59 = 1114303i64;
    l60 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    vm.set_mapped_i32(g_map, 32usize, l61)?;
    l62 = 1114304i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    vm.set_mapped_i32(g_map, 33usize, l64)?;
    l65 = 1114307i64;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    vm.set_mapped_i32(g_map, 34usize, l67)?;
    l68 = 1114315i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    vm.set_mapped_i32(g_map, 35usize, l70)?;
    l71 = 1114316i64;
    l72 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    vm.set_mapped_i32(g_map, 36usize, l73)?;
    l74 = 1114318i64;
    l75 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i64_store(vm, 0, l76, 0u32, l74)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    vm.set_mapped_i32(g_map, 37usize, l76)?;
    l77 = 1114319i64;
    l78 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l79 = s_i32_0;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    vm.set_mapped_i32(g_map, 38usize, l79)?;
    l80 = 1114347i64;
    l81 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    vm.set_mapped_i32(g_map, 39usize, l82)?;
    l83 = 1114348i64;
    l84 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i64_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    vm.set_mapped_i32(g_map, 40usize, l85)?;
    l86 = 1114358i64;
    l87 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    vm.set_mapped_i32(g_map, 41usize, l88)?;
    vm.deduct_1(host)?;
    l89 = 1114359i64;
    l90 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    vm.set_mapped_i32(g_map, 42usize, l91)?;
    l92 = 1114360i64;
    l93 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    vm.set_mapped_i32(g_map, 43usize, l94)?;
    l95 = 1114361i64;
    l96 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i64_store(vm, 0, l97, 0u32, l95)?;
    ops::i64_store(vm, 0, l97, 8u32, l96)?;
    vm.set_mapped_i32(g_map, 44usize, l97)?;
    l98 = 1114362i64;
    l99 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l100 = s_i32_0;
    ops::i64_store(vm, 0, l100, 0u32, l98)?;
    ops::i64_store(vm, 0, l100, 8u32, l99)?;
    vm.set_mapped_i32(g_map, 45usize, l100)?;
    l101 = 1114363i64;
    l102 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l103 = s_i32_0;
    ops::i64_store(vm, 0, l103, 0u32, l101)?;
    ops::i64_store(vm, 0, l103, 8u32, l102)?;
    vm.set_mapped_i32(g_map, 46usize, l103)?;
    l104 = 1114367i64;
    l105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i64_store(vm, 0, l106, 0u32, l104)?;
    ops::i64_store(vm, 0, l106, 8u32, l105)?;
    vm.set_mapped_i32(g_map, 47usize, l106)?;
    l107 = 1114368i64;
    l108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i64_store(vm, 0, l109, 0u32, l107)?;
    ops::i64_store(vm, 0, l109, 8u32, l108)?;
    vm.set_mapped_i32(g_map, 48usize, l109)?;
    l110 = 1114370i64;
    l111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    vm.set_mapped_i32(g_map, 49usize, l112)?;
    l113 = 1114371i64;
    l114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i64_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    vm.set_mapped_i32(g_map, 50usize, l115)?;
    l116 = 1114372i64;
    l117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i64_store(vm, 0, l118, 0u32, l116)?;
    ops::i64_store(vm, 0, l118, 8u32, l117)?;
    vm.set_mapped_i32(g_map, 51usize, l118)?;
    l119 = 1114373i64;
    l120 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l121 = s_i32_0;
    ops::i64_store(vm, 0, l121, 0u32, l119)?;
    ops::i64_store(vm, 0, l121, 8u32, l120)?;
    vm.set_mapped_i32(g_map, 52usize, l121)?;
    l122 = 1114374i64;
    l123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i64_store(vm, 0, l124, 0u32, l122)?;
    ops::i64_store(vm, 0, l124, 8u32, l123)?;
    vm.set_mapped_i32(g_map, 53usize, l124)?;
    l125 = 1114375i64;
    l126 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i64_store(vm, 0, l127, 0u32, l125)?;
    ops::i64_store(vm, 0, l127, 8u32, l126)?;
    vm.set_mapped_i32(g_map, 54usize, l127)?;
    l128 = 1114376i64;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    vm.set_mapped_i32(g_map, 55usize, l130)?;
    l131 = 1114380i64;
    l132 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l133 = s_i32_0;
    ops::i64_store(vm, 0, l133, 0u32, l131)?;
    ops::i64_store(vm, 0, l133, 8u32, l132)?;
    vm.set_mapped_i32(g_map, 56usize, l133)?;
    l134 = 1114381i64;
    l135 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l136 = s_i32_0;
    ops::i64_store(vm, 0, l136, 0u32, l134)?;
    ops::i64_store(vm, 0, l136, 8u32, l135)?;
    vm.set_mapped_i32(g_map, 57usize, l136)?;
    l137 = 1114382i64;
    l138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i64_store(vm, 0, l139, 0u32, l137)?;
    ops::i64_store(vm, 0, l139, 8u32, l138)?;
    vm.set_mapped_i32(g_map, 58usize, l139)?;
    vm.deduct_1(host)?;
    l140 = 1114383i64;
    l141 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i64_store(vm, 0, l142, 0u32, l140)?;
    ops::i64_store(vm, 0, l142, 8u32, l141)?;
    vm.set_mapped_i32(g_map, 59usize, l142)?;
    l143 = 1114386i64;
    l144 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i64_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    vm.set_mapped_i32(g_map, 60usize, l145)?;
    l146 = 1114387i64;
    l147 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l148 = s_i32_0;
    ops::i64_store(vm, 0, l148, 0u32, l146)?;
    ops::i64_store(vm, 0, l148, 8u32, l147)?;
    vm.set_mapped_i32(g_map, 61usize, l148)?;
    l149 = 1114388i64;
    l150 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l151 = s_i32_0;
    ops::i64_store(vm, 0, l151, 0u32, l149)?;
    ops::i64_store(vm, 0, l151, 8u32, l150)?;
    vm.set_mapped_i32(g_map, 62usize, l151)?;
    l152 = 1114390i64;
    l153 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i64_store(vm, 0, l154, 0u32, l152)?;
    ops::i64_store(vm, 0, l154, 8u32, l153)?;
    vm.set_mapped_i32(g_map, 63usize, l154)?;
    l155 = 1114391i64;
    l156 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l157 = s_i32_0;
    ops::i64_store(vm, 0, l157, 0u32, l155)?;
    ops::i64_store(vm, 0, l157, 8u32, l156)?;
    vm.set_mapped_i32(g_map, 64usize, l157)?;
    l158 = 1114392i64;
    l159 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l160 = s_i32_0;
    ops::i64_store(vm, 0, l160, 0u32, l158)?;
    ops::i64_store(vm, 0, l160, 8u32, l159)?;
    vm.set_mapped_i32(g_map, 65usize, l160)?;
    l161 = 1114408i64;
    l162 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l163 = s_i32_0;
    ops::i64_store(vm, 0, l163, 0u32, l161)?;
    ops::i64_store(vm, 0, l163, 8u32, l162)?;
    vm.set_mapped_i32(g_map, 66usize, l163)?;
    l164 = 1114410i64;
    l165 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i64_store(vm, 0, l166, 0u32, l164)?;
    ops::i64_store(vm, 0, l166, 8u32, l165)?;
    vm.set_mapped_i32(g_map, 67usize, l166)?;
    l167 = 1114411i64;
    l168 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l169 = s_i32_0;
    ops::i64_store(vm, 0, l169, 0u32, l167)?;
    ops::i64_store(vm, 0, l169, 8u32, l168)?;
    vm.set_mapped_i32(g_map, 68usize, l169)?;
    l170 = 1114412i64;
    l171 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l172 = s_i32_0;
    ops::i64_store(vm, 0, l172, 0u32, l170)?;
    ops::i64_store(vm, 0, l172, 8u32, l171)?;
    vm.set_mapped_i32(g_map, 69usize, l172)?;
    l173 = 1114413i64;
    l174 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i64_store(vm, 0, l175, 0u32, l173)?;
    ops::i64_store(vm, 0, l175, 8u32, l174)?;
    vm.set_mapped_i32(g_map, 70usize, l175)?;
    l176 = 1114414i64;
    l177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l178 = s_i32_0;
    ops::i64_store(vm, 0, l178, 0u32, l176)?;
    ops::i64_store(vm, 0, l178, 8u32, l177)?;
    vm.set_mapped_i32(g_map, 71usize, l178)?;
    l179 = 1114415i64;
    l180 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l181 = s_i32_0;
    ops::i64_store(vm, 0, l181, 0u32, l179)?;
    ops::i64_store(vm, 0, l181, 8u32, l180)?;
    vm.set_mapped_i32(g_map, 72usize, l181)?;
    l182 = 1114418i64;
    l183 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l184 = s_i32_0;
    ops::i64_store(vm, 0, l184, 0u32, l182)?;
    ops::i64_store(vm, 0, l184, 8u32, l183)?;
    vm.set_mapped_i32(g_map, 73usize, l184)?;
    l185 = 1114420i64;
    l186 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l187 = s_i32_0;
    ops::i64_store(vm, 0, l187, 0u32, l185)?;
    ops::i64_store(vm, 0, l187, 8u32, l186)?;
    vm.set_mapped_i32(g_map, 74usize, l187)?;
    l188 = 1114422i64;
    l189 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l190 = s_i32_0;
    ops::i64_store(vm, 0, l190, 0u32, l188)?;
    ops::i64_store(vm, 0, l190, 8u32, l189)?;
    vm.set_mapped_i32(g_map, 75usize, l190)?;
    l191 = 1114423i64;
    vm.deduct_1(host)?;
    l192 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l193 = s_i32_0;
    ops::i64_store(vm, 0, l193, 0u32, l191)?;
    ops::i64_store(vm, 0, l193, 8u32, l192)?;
    vm.set_mapped_i32(g_map, 76usize, l193)?;
    l194 = 1114424i64;
    l195 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l196 = s_i32_0;
    ops::i64_store(vm, 0, l196, 0u32, l194)?;
    ops::i64_store(vm, 0, l196, 8u32, l195)?;
    vm.set_mapped_i32(g_map, 77usize, l196)?;
    l197 = 1114425i64;
    l198 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l199 = s_i32_0;
    ops::i64_store(vm, 0, l199, 0u32, l197)?;
    ops::i64_store(vm, 0, l199, 8u32, l198)?;
    vm.set_mapped_i32(g_map, 78usize, l199)?;
    l200 = 1114426i64;
    l201 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l202 = s_i32_0;
    ops::i64_store(vm, 0, l202, 0u32, l200)?;
    ops::i64_store(vm, 0, l202, 8u32, l201)?;
    vm.set_mapped_i32(g_map, 79usize, l202)?;
    l203 = 1114427i64;
    l204 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l205 = s_i32_0;
    ops::i64_store(vm, 0, l205, 0u32, l203)?;
    ops::i64_store(vm, 0, l205, 8u32, l204)?;
    vm.set_mapped_i32(g_map, 80usize, l205)?;
    l206 = 1114428i64;
    l207 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l208 = s_i32_0;
    ops::i64_store(vm, 0, l208, 0u32, l206)?;
    ops::i64_store(vm, 0, l208, 8u32, l207)?;
    vm.set_mapped_i32(g_map, 81usize, l208)?;
    l209 = 1114452i64;
    l210 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l211 = s_i32_0;
    ops::i64_store(vm, 0, l211, 0u32, l209)?;
    ops::i64_store(vm, 0, l211, 8u32, l210)?;
    vm.set_mapped_i32(g_map, 82usize, l211)?;
    l212 = 1114453i64;
    l213 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l214 = s_i32_0;
    ops::i64_store(vm, 0, l214, 0u32, l212)?;
    ops::i64_store(vm, 0, l214, 8u32, l213)?;
    vm.set_mapped_i32(g_map, 83usize, l214)?;
    l215 = 1114500i64;
    l216 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l217 = s_i32_0;
    ops::i64_store(vm, 0, l217, 0u32, l215)?;
    ops::i64_store(vm, 0, l217, 8u32, l216)?;
    vm.set_mapped_i32(g_map, 84usize, l217)?;
    l218 = 1114501i64;
    l219 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l220 = s_i32_0;
    ops::i64_store(vm, 0, l220, 0u32, l218)?;
    ops::i64_store(vm, 0, l220, 8u32, l219)?;
    vm.set_mapped_i32(g_map, 85usize, l220)?;
    l221 = 1114502i64;
    l222 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l223 = s_i32_0;
    ops::i64_store(vm, 0, l223, 0u32, l221)?;
    ops::i64_store(vm, 0, l223, 8u32, l222)?;
    vm.set_mapped_i32(g_map, 86usize, l223)?;
    l224 = 1114503i64;
    l225 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l226 = s_i32_0;
    ops::i64_store(vm, 0, l226, 0u32, l224)?;
    ops::i64_store(vm, 0, l226, 8u32, l225)?;
    vm.set_mapped_i32(g_map, 87usize, l226)?;
    l227 = 1114505i64;
    l228 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l229 = s_i32_0;
    ops::i64_store(vm, 0, l229, 0u32, l227)?;
    ops::i64_store(vm, 0, l229, 8u32, l228)?;
    vm.set_mapped_i32(g_map, 88usize, l229)?;
    l230 = 1114506i64;
    l231 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l232 = s_i32_0;
    ops::i64_store(vm, 0, l232, 0u32, l230)?;
    ops::i64_store(vm, 0, l232, 8u32, l231)?;
    vm.set_mapped_i32(g_map, 89usize, l232)?;
    l233 = 1114507i64;
    l234 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l235 = s_i32_0;
    ops::i64_store(vm, 0, l235, 0u32, l233)?;
    ops::i64_store(vm, 0, l235, 8u32, l234)?;
    vm.set_mapped_i32(g_map, 90usize, l235)?;
    l236 = 1114508i64;
    l237 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l238 = s_i32_0;
    ops::i64_store(vm, 0, l238, 0u32, l236)?;
    ops::i64_store(vm, 0, l238, 8u32, l237)?;
    vm.set_mapped_i32(g_map, 91usize, l238)?;
    l239 = 1114509i64;
    l240 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l241 = s_i32_0;
    ops::i64_store(vm, 0, l241, 0u32, l239)?;
    ops::i64_store(vm, 0, l241, 8u32, l240)?;
    vm.set_mapped_i32(g_map, 92usize, l241)?;
    l242 = 1114623i64;
    vm.deduct_1(host)?;
    l243 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l244 = s_i32_0;
    ops::i64_store(vm, 0, l244, 0u32, l242)?;
    ops::i64_store(vm, 0, l244, 8u32, l243)?;
    vm.set_mapped_i32(g_map, 93usize, l244)?;
    l245 = 1114624i64;
    l246 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l247 = s_i32_0;
    ops::i64_store(vm, 0, l247, 0u32, l245)?;
    ops::i64_store(vm, 0, l247, 8u32, l246)?;
    vm.set_mapped_i32(g_map, 94usize, l247)?;
    l248 = 1114625i64;
    l249 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l250 = s_i32_0;
    ops::i64_store(vm, 0, l250, 0u32, l248)?;
    ops::i64_store(vm, 0, l250, 8u32, l249)?;
    vm.set_mapped_i32(g_map, 95usize, l250)?;
    l251 = 1114626i64;
    l252 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l253 = s_i32_0;
    ops::i64_store(vm, 0, l253, 0u32, l251)?;
    ops::i64_store(vm, 0, l253, 8u32, l252)?;
    vm.set_mapped_i32(g_map, 96usize, l253)?;
    l254 = 1114627i64;
    l255 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l256 = s_i32_0;
    ops::i64_store(vm, 0, l256, 0u32, l254)?;
    ops::i64_store(vm, 0, l256, 8u32, l255)?;
    vm.set_mapped_i32(g_map, 97usize, l256)?;
    l257 = 1114628i64;
    l258 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l259 = s_i32_0;
    ops::i64_store(vm, 0, l259, 0u32, l257)?;
    ops::i64_store(vm, 0, l259, 8u32, l258)?;
    vm.set_mapped_i32(g_map, 98usize, l259)?;
    l260 = 1114629i64;
    l261 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l262 = s_i32_0;
    ops::i64_store(vm, 0, l262, 0u32, l260)?;
    ops::i64_store(vm, 0, l262, 8u32, l261)?;
    vm.set_mapped_i32(g_map, 99usize, l262)?;
    l263 = 1114630i64;
    l264 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l265 = s_i32_0;
    ops::i64_store(vm, 0, l265, 0u32, l263)?;
    ops::i64_store(vm, 0, l265, 8u32, l264)?;
    vm.set_mapped_i32(g_map, 100usize, l265)?;
    l266 = 1114647i64;
    l267 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l268 = s_i32_0;
    ops::i64_store(vm, 0, l268, 0u32, l266)?;
    ops::i64_store(vm, 0, l268, 8u32, l267)?;
    vm.set_mapped_i32(g_map, 101usize, l268)?;
    l269 = 1114651i64;
    l270 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l271 = s_i32_0;
    ops::i64_store(vm, 0, l271, 0u32, l269)?;
    ops::i64_store(vm, 0, l271, 8u32, l270)?;
    vm.set_mapped_i32(g_map, 102usize, l271)?;
    l272 = 1114652i64;
    l273 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l274 = s_i32_0;
    ops::i64_store(vm, 0, l274, 0u32, l272)?;
    ops::i64_store(vm, 0, l274, 8u32, l273)?;
    vm.set_mapped_i32(g_map, 103usize, l274)?;
    l275 = 1114653i64;
    l276 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l277 = s_i32_0;
    ops::i64_store(vm, 0, l277, 0u32, l275)?;
    ops::i64_store(vm, 0, l277, 8u32, l276)?;
    vm.set_mapped_i32(g_map, 104usize, l277)?;
    l278 = 1114654i64;
    l279 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l280 = s_i32_0;
    ops::i64_store(vm, 0, l280, 0u32, l278)?;
    ops::i64_store(vm, 0, l280, 8u32, l279)?;
    vm.set_mapped_i32(g_map, 105usize, l280)?;
    l281 = 1114655i64;
    l282 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l283 = s_i32_0;
    ops::i64_store(vm, 0, l283, 0u32, l281)?;
    ops::i64_store(vm, 0, l283, 8u32, l282)?;
    vm.set_mapped_i32(g_map, 106usize, l283)?;
    l284 = 1114656i64;
    l285 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l286 = s_i32_0;
    ops::i64_store(vm, 0, l286, 0u32, l284)?;
    ops::i64_store(vm, 0, l286, 8u32, l285)?;
    vm.set_mapped_i32(g_map, 107usize, l286)?;
    l287 = 1114657i64;
    l288 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l289 = s_i32_0;
    ops::i64_store(vm, 0, l289, 0u32, l287)?;
    ops::i64_store(vm, 0, l289, 8u32, l288)?;
    vm.set_mapped_i32(g_map, 108usize, l289)?;
    l290 = 1114658i64;
    l291 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l292 = s_i32_0;
    ops::i64_store(vm, 0, l292, 0u32, l290)?;
    ops::i64_store(vm, 0, l292, 8u32, l291)?;
    vm.set_mapped_i32(g_map, 109usize, l292)?;
    l293 = 1114659i64;
    l294 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l295 = s_i32_0;
    ops::i64_store(vm, 0, l295, 0u32, l293)?;
    ops::i64_store(vm, 0, l295, 8u32, l294)?;
    vm.set_mapped_i32(g_map, 110usize, l295)?;
    l296 = 1114660i64;
    l297 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l298 = s_i32_0;
    ops::i64_store(vm, 0, l298, 0u32, l296)?;
    ops::i64_store(vm, 0, l298, 8u32, l297)?;
    vm.set_mapped_i32(g_map, 111usize, l298)?;
    l299 = 1114661i64;
    l300 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l301 = s_i32_0;
    ops::i64_store(vm, 0, l301, 0u32, l299)?;
    ops::i64_store(vm, 0, l301, 8u32, l300)?;
    vm.set_mapped_i32(g_map, 112usize, l301)?;
    l302 = 1114662i64;
    l303 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l304 = s_i32_0;
    ops::i64_store(vm, 0, l304, 0u32, l302)?;
    ops::i64_store(vm, 0, l304, 8u32, l303)?;
    vm.set_mapped_i32(g_map, 113usize, l304)?;
    l305 = 1114663i64;
    l306 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l307 = s_i32_0;
    ops::i64_store(vm, 0, l307, 0u32, l305)?;
    ops::i64_store(vm, 0, l307, 8u32, l306)?;
    vm.set_mapped_i32(g_map, 114usize, l307)?;
    l308 = 1114664i64;
    l309 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l310 = s_i32_0;
    ops::i64_store(vm, 0, l310, 0u32, l308)?;
    ops::i64_store(vm, 0, l310, 8u32, l309)?;
    vm.set_mapped_i32(g_map, 115usize, l310)?;
    l311 = 1114665i64;
    l312 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l313 = s_i32_0;
    ops::i64_store(vm, 0, l313, 0u32, l311)?;
    ops::i64_store(vm, 0, l313, 8u32, l312)?;
    vm.set_mapped_i32(g_map, 116usize, l313)?;
    l314 = 1114666i64;
    l315 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l316 = s_i32_0;
    ops::i64_store(vm, 0, l316, 0u32, l314)?;
    ops::i64_store(vm, 0, l316, 8u32, l315)?;
    vm.set_mapped_i32(g_map, 117usize, l316)?;
    l317 = 1114667i64;
    l318 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l319 = s_i32_0;
    ops::i64_store(vm, 0, l319, 0u32, l317)?;
    ops::i64_store(vm, 0, l319, 8u32, l318)?;
    vm.set_mapped_i32(g_map, 118usize, l319)?;
    l320 = 1114668i64;
    l321 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l322 = s_i32_0;
    ops::i64_store(vm, 0, l322, 0u32, l320)?;
    ops::i64_store(vm, 0, l322, 8u32, l321)?;
    vm.set_mapped_i32(g_map, 119usize, l322)?;
    l323 = 1114669i64;
    l324 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l325 = s_i32_0;
    ops::i64_store(vm, 0, l325, 0u32, l323)?;
    ops::i64_store(vm, 0, l325, 8u32, l324)?;
    vm.set_mapped_i32(g_map, 120usize, l325)?;
    l326 = 1114670i64;
    l327 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l328 = s_i32_0;
    ops::i64_store(vm, 0, l328, 0u32, l326)?;
    ops::i64_store(vm, 0, l328, 8u32, l327)?;
    vm.set_mapped_i32(g_map, 121usize, l328)?;
    l329 = 1114671i64;
    l330 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l331 = s_i32_0;
    ops::i64_store(vm, 0, l331, 0u32, l329)?;
    ops::i64_store(vm, 0, l331, 8u32, l330)?;
    vm.set_mapped_i32(g_map, 122usize, l331)?;
    l332 = 1114672i64;
    l333 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l334 = s_i32_0;
    ops::i64_store(vm, 0, l334, 0u32, l332)?;
    ops::i64_store(vm, 0, l334, 8u32, l333)?;
    vm.set_mapped_i32(g_map, 123usize, l334)?;
    l335 = 1114673i64;
    l336 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l337 = s_i32_0;
    ops::i64_store(vm, 0, l337, 0u32, l335)?;
    ops::i64_store(vm, 0, l337, 8u32, l336)?;
    vm.set_mapped_i32(g_map, 124usize, l337)?;
    l338 = 1114677i64;
    l339 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l340 = s_i32_0;
    ops::i64_store(vm, 0, l340, 0u32, l338)?;
    ops::i64_store(vm, 0, l340, 8u32, l339)?;
    vm.set_mapped_i32(g_map, 125usize, l340)?;
    l341 = 1114678i64;
    l342 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l343 = s_i32_0;
    ops::i64_store(vm, 0, l343, 0u32, l341)?;
    ops::i64_store(vm, 0, l343, 8u32, l342)?;
    vm.set_mapped_i32(g_map, 126usize, l343)?;
    l344 = 1114679i64;
    l345 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l346 = s_i32_0;
    ops::i64_store(vm, 0, l346, 0u32, l344)?;
    ops::i64_store(vm, 0, l346, 8u32, l345)?;
    vm.set_mapped_i32(g_map, 127usize, l346)?;
    l347 = 1114680i64;
    l348 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l349 = s_i32_0;
    ops::i64_store(vm, 0, l349, 0u32, l347)?;
    ops::i64_store(vm, 0, l349, 8u32, l348)?;
    vm.set_mapped_i32(g_map, 128usize, l349)?;
    l350 = 1114681i64;
    l351 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l352 = s_i32_0;
    ops::i64_store(vm, 0, l352, 0u32, l350)?;
    ops::i64_store(vm, 0, l352, 8u32, l351)?;
    vm.set_mapped_i32(g_map, 129usize, l352)?;
    l353 = 1114682i64;
    l354 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l355 = s_i32_0;
    ops::i64_store(vm, 0, l355, 0u32, l353)?;
    ops::i64_store(vm, 0, l355, 8u32, l354)?;
    vm.set_mapped_i32(g_map, 130usize, l355)?;
    l356 = 1114683i64;
    l357 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l358 = s_i32_0;
    ops::i64_store(vm, 0, l358, 0u32, l356)?;
    ops::i64_store(vm, 0, l358, 8u32, l357)?;
    vm.set_mapped_i32(g_map, 131usize, l358)?;
    l359 = 1114684i64;
    l360 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l361 = s_i32_0;
    ops::i64_store(vm, 0, l361, 0u32, l359)?;
    ops::i64_store(vm, 0, l361, 8u32, l360)?;
    vm.set_mapped_i32(g_map, 132usize, l361)?;
    l362 = 1114685i64;
    l363 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l364 = s_i32_0;
    ops::i64_store(vm, 0, l364, 0u32, l362)?;
    ops::i64_store(vm, 0, l364, 8u32, l363)?;
    vm.set_mapped_i32(g_map, 133usize, l364)?;
    l365 = 1114686i64;
    l366 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l367 = s_i32_0;
    ops::i64_store(vm, 0, l367, 0u32, l365)?;
    ops::i64_store(vm, 0, l367, 8u32, l366)?;
    vm.set_mapped_i32(g_map, 134usize, l367)?;
    l368 = 1114687i64;
    l369 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l370 = s_i32_0;
    ops::i64_store(vm, 0, l370, 0u32, l368)?;
    ops::i64_store(vm, 0, l370, 8u32, l369)?;
    vm.set_mapped_i32(g_map, 135usize, l370)?;
    l371 = 1114688i64;
    l372 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l373 = s_i32_0;
    ops::i64_store(vm, 0, l373, 0u32, l371)?;
    ops::i64_store(vm, 0, l373, 8u32, l372)?;
    vm.set_mapped_i32(g_map, 136usize, l373)?;
    l374 = 1114689i64;
    l375 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l376 = s_i32_0;
    ops::i64_store(vm, 0, l376, 0u32, l374)?;
    ops::i64_store(vm, 0, l376, 8u32, l375)?;
    vm.set_mapped_i32(g_map, 137usize, l376)?;
    l377 = 1114690i64;
    l378 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l379 = s_i32_0;
    ops::i64_store(vm, 0, l379, 0u32, l377)?;
    ops::i64_store(vm, 0, l379, 8u32, l378)?;
    vm.set_mapped_i32(g_map, 138usize, l379)?;
    l380 = 1114691i64;
    l381 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l382 = s_i32_0;
    ops::i64_store(vm, 0, l382, 0u32, l380)?;
    ops::i64_store(vm, 0, l382, 8u32, l381)?;
    vm.set_mapped_i32(g_map, 139usize, l382)?;
    l383 = 1114692i64;
    l384 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l385 = s_i32_0;
    ops::i64_store(vm, 0, l385, 0u32, l383)?;
    ops::i64_store(vm, 0, l385, 8u32, l384)?;
    vm.set_mapped_i32(g_map, 140usize, l385)?;
    l386 = 1114693i64;
    l387 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l388 = s_i32_0;
    ops::i64_store(vm, 0, l388, 0u32, l386)?;
    ops::i64_store(vm, 0, l388, 8u32, l387)?;
    vm.set_mapped_i32(g_map, 141usize, l388)?;
    l389 = 1114694i64;
    l390 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l391 = s_i32_0;
    ops::i64_store(vm, 0, l391, 0u32, l389)?;
    ops::i64_store(vm, 0, l391, 8u32, l390)?;
    vm.set_mapped_i32(g_map, 142usize, l391)?;
    l392 = 1114695i64;
    l393 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l394 = s_i32_0;
    ops::i64_store(vm, 0, l394, 0u32, l392)?;
    ops::i64_store(vm, 0, l394, 8u32, l393)?;
    vm.set_mapped_i32(g_map, 143usize, l394)?;
    l395 = 1114696i64;
    l396 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l397 = s_i32_0;
    ops::i64_store(vm, 0, l397, 0u32, l395)?;
    ops::i64_store(vm, 0, l397, 8u32, l396)?;
    vm.set_mapped_i32(g_map, 144usize, l397)?;
    l398 = 1114697i64;
    l399 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l400 = s_i32_0;
    ops::i64_store(vm, 0, l400, 0u32, l398)?;
    ops::i64_store(vm, 0, l400, 8u32, l399)?;
    vm.set_mapped_i32(g_map, 145usize, l400)?;
    l401 = 1114698i64;
    l402 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l403 = s_i32_0;
    ops::i64_store(vm, 0, l403, 0u32, l401)?;
    ops::i64_store(vm, 0, l403, 8u32, l402)?;
    vm.set_mapped_i32(g_map, 146usize, l403)?;
    l404 = 1114699i64;
    l405 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l406 = s_i32_0;
    ops::i64_store(vm, 0, l406, 0u32, l404)?;
    ops::i64_store(vm, 0, l406, 8u32, l405)?;
    vm.set_mapped_i32(g_map, 147usize, l406)?;
    l407 = 1114700i64;
    l408 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l409 = s_i32_0;
    ops::i64_store(vm, 0, l409, 0u32, l407)?;
    ops::i64_store(vm, 0, l409, 8u32, l408)?;
    vm.set_mapped_i32(g_map, 148usize, l409)?;
    l410 = 1114701i64;
    l411 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l412 = s_i32_0;
    ops::i64_store(vm, 0, l412, 0u32, l410)?;
    ops::i64_store(vm, 0, l412, 8u32, l411)?;
    vm.set_mapped_i32(g_map, 149usize, l412)?;
    l413 = 1114702i64;
    l414 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l415 = s_i32_0;
    ops::i64_store(vm, 0, l415, 0u32, l413)?;
    ops::i64_store(vm, 0, l415, 8u32, l414)?;
    vm.set_mapped_i32(g_map, 150usize, l415)?;
    l416 = 1114703i64;
    l417 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l418 = s_i32_0;
    ops::i64_store(vm, 0, l418, 0u32, l416)?;
    ops::i64_store(vm, 0, l418, 8u32, l417)?;
    vm.set_mapped_i32(g_map, 151usize, l418)?;
    l419 = 1114704i64;
    l420 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l421 = s_i32_0;
    ops::i64_store(vm, 0, l421, 0u32, l419)?;
    ops::i64_store(vm, 0, l421, 8u32, l420)?;
    vm.set_mapped_i32(g_map, 152usize, l421)?;
    l422 = 1114705i64;
    l423 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l424 = s_i32_0;
    ops::i64_store(vm, 0, l424, 0u32, l422)?;
    ops::i64_store(vm, 0, l424, 8u32, l423)?;
    vm.set_mapped_i32(g_map, 153usize, l424)?;
    l425 = 1114706i64;
    l426 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l427 = s_i32_0;
    ops::i64_store(vm, 0, l427, 0u32, l425)?;
    ops::i64_store(vm, 0, l427, 8u32, l426)?;
    vm.set_mapped_i32(g_map, 154usize, l427)?;
    l428 = 1114707i64;
    l429 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l430 = s_i32_0;
    ops::i64_store(vm, 0, l430, 0u32, l428)?;
    ops::i64_store(vm, 0, l430, 8u32, l429)?;
    vm.set_mapped_i32(g_map, 155usize, l430)?;
    l431 = 1114708i64;
    l432 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l433 = s_i32_0;
    ops::i64_store(vm, 0, l433, 0u32, l431)?;
    ops::i64_store(vm, 0, l433, 8u32, l432)?;
    vm.set_mapped_i32(g_map, 156usize, l433)?;
    l434 = 1114709i64;
    l435 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l436 = s_i32_0;
    ops::i64_store(vm, 0, l436, 0u32, l434)?;
    ops::i64_store(vm, 0, l436, 8u32, l435)?;
    vm.set_mapped_i32(g_map, 157usize, l436)?;
    l437 = 1114710i64;
    l438 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l439 = s_i32_0;
    ops::i64_store(vm, 0, l439, 0u32, l437)?;
    ops::i64_store(vm, 0, l439, 8u32, l438)?;
    vm.set_mapped_i32(g_map, 158usize, l439)?;
    l440 = 1114711i64;
    l441 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l442 = s_i32_0;
    ops::i64_store(vm, 0, l442, 0u32, l440)?;
    ops::i64_store(vm, 0, l442, 8u32, l441)?;
    vm.set_mapped_i32(g_map, 159usize, l442)?;
    l443 = 1114712i64;
    l444 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l445 = s_i32_0;
    ops::i64_store(vm, 0, l445, 0u32, l443)?;
    ops::i64_store(vm, 0, l445, 8u32, l444)?;
    vm.set_mapped_i32(g_map, 160usize, l445)?;
    l446 = 1114713i64;
    l447 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l448 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l448, 0u32, l446)?;
    ops::i64_store(vm, 0, l448, 8u32, l447)?;
    vm.set_mapped_i32(g_map, 161usize, l448)?;
    l449 = 1114714i64;
    l450 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l451 = s_i32_0;
    ops::i64_store(vm, 0, l451, 0u32, l449)?;
    ops::i64_store(vm, 0, l451, 8u32, l450)?;
    vm.set_mapped_i32(g_map, 162usize, l451)?;
    l452 = 1114715i64;
    l453 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l454 = s_i32_0;
    ops::i64_store(vm, 0, l454, 0u32, l452)?;
    ops::i64_store(vm, 0, l454, 8u32, l453)?;
    vm.set_mapped_i32(g_map, 163usize, l454)?;
    l455 = 1114716i64;
    l456 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l457 = s_i32_0;
    ops::i64_store(vm, 0, l457, 0u32, l455)?;
    ops::i64_store(vm, 0, l457, 8u32, l456)?;
    vm.set_mapped_i32(g_map, 164usize, l457)?;
    l458 = 1114717i64;
    l459 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l460 = s_i32_0;
    ops::i64_store(vm, 0, l460, 0u32, l458)?;
    ops::i64_store(vm, 0, l460, 8u32, l459)?;
    vm.set_mapped_i32(g_map, 165usize, l460)?;
    l461 = 1114718i64;
    l462 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l463 = s_i32_0;
    ops::i64_store(vm, 0, l463, 0u32, l461)?;
    ops::i64_store(vm, 0, l463, 8u32, l462)?;
    vm.set_mapped_i32(g_map, 166usize, l463)?;
    l464 = 1114719i64;
    l465 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l466 = s_i32_0;
    ops::i64_store(vm, 0, l466, 0u32, l464)?;
    ops::i64_store(vm, 0, l466, 8u32, l465)?;
    vm.set_mapped_i32(g_map, 167usize, l466)?;
    l467 = 1114720i64;
    l468 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l469 = s_i32_0;
    ops::i64_store(vm, 0, l469, 0u32, l467)?;
    ops::i64_store(vm, 0, l469, 8u32, l468)?;
    vm.set_mapped_i32(g_map, 168usize, l469)?;
    l470 = 1114721i64;
    l471 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l472 = s_i32_0;
    ops::i64_store(vm, 0, l472, 0u32, l470)?;
    ops::i64_store(vm, 0, l472, 8u32, l471)?;
    vm.set_mapped_i32(g_map, 169usize, l472)?;
    l473 = 1114722i64;
    l474 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l475 = s_i32_0;
    ops::i64_store(vm, 0, l475, 0u32, l473)?;
    ops::i64_store(vm, 0, l475, 8u32, l474)?;
    vm.set_mapped_i32(g_map, 170usize, l475)?;
    l476 = 1114723i64;
    l477 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l478 = s_i32_0;
    ops::i64_store(vm, 0, l478, 0u32, l476)?;
    ops::i64_store(vm, 0, l478, 8u32, l477)?;
    vm.set_mapped_i32(g_map, 171usize, l478)?;
    l479 = 1114724i64;
    l480 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l481 = s_i32_0;
    ops::i64_store(vm, 0, l481, 0u32, l479)?;
    ops::i64_store(vm, 0, l481, 8u32, l480)?;
    vm.set_mapped_i32(g_map, 172usize, l481)?;
    l482 = 1114725i64;
    l483 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l484 = s_i32_0;
    ops::i64_store(vm, 0, l484, 0u32, l482)?;
    ops::i64_store(vm, 0, l484, 8u32, l483)?;
    vm.set_mapped_i32(g_map, 173usize, l484)?;
    l485 = 1114726i64;
    l486 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l487 = s_i32_0;
    ops::i64_store(vm, 0, l487, 0u32, l485)?;
    ops::i64_store(vm, 0, l487, 8u32, l486)?;
    vm.set_mapped_i32(g_map, 174usize, l487)?;
    l488 = 1114727i64;
    l489 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l490 = s_i32_0;
    ops::i64_store(vm, 0, l490, 0u32, l488)?;
    ops::i64_store(vm, 0, l490, 8u32, l489)?;
    vm.set_mapped_i32(g_map, 175usize, l490)?;
    l491 = 1114728i64;
    l492 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l493 = s_i32_0;
    ops::i64_store(vm, 0, l493, 0u32, l491)?;
    ops::i64_store(vm, 0, l493, 8u32, l492)?;
    vm.set_mapped_i32(g_map, 176usize, l493)?;
    l494 = 1114729i64;
    l495 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l496 = s_i32_0;
    ops::i64_store(vm, 0, l496, 0u32, l494)?;
    ops::i64_store(vm, 0, l496, 8u32, l495)?;
    vm.set_mapped_i32(g_map, 177usize, l496)?;
    l497 = 1114730i64;
    l498 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l499 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l499, 0u32, l497)?;
    ops::i64_store(vm, 0, l499, 8u32, l498)?;
    vm.set_mapped_i32(g_map, 178usize, l499)?;
    l500 = 1114731i64;
    l501 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l502 = s_i32_0;
    ops::i64_store(vm, 0, l502, 0u32, l500)?;
    ops::i64_store(vm, 0, l502, 8u32, l501)?;
    vm.set_mapped_i32(g_map, 179usize, l502)?;
    l503 = 1114732i64;
    l504 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l505 = s_i32_0;
    ops::i64_store(vm, 0, l505, 0u32, l503)?;
    ops::i64_store(vm, 0, l505, 8u32, l504)?;
    vm.set_mapped_i32(g_map, 180usize, l505)?;
    l506 = 1114733i64;
    l507 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l508 = s_i32_0;
    ops::i64_store(vm, 0, l508, 0u32, l506)?;
    ops::i64_store(vm, 0, l508, 8u32, l507)?;
    vm.set_mapped_i32(g_map, 181usize, l508)?;
    l509 = 1114734i64;
    l510 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l511 = s_i32_0;
    ops::i64_store(vm, 0, l511, 0u32, l509)?;
    ops::i64_store(vm, 0, l511, 8u32, l510)?;
    vm.set_mapped_i32(g_map, 182usize, l511)?;
    l512 = 1114735i64;
    l513 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l514 = s_i32_0;
    ops::i64_store(vm, 0, l514, 0u32, l512)?;
    ops::i64_store(vm, 0, l514, 8u32, l513)?;
    vm.set_mapped_i32(g_map, 183usize, l514)?;
    l515 = 1114736i64;
    l516 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l517 = s_i32_0;
    ops::i64_store(vm, 0, l517, 0u32, l515)?;
    ops::i64_store(vm, 0, l517, 8u32, l516)?;
    vm.set_mapped_i32(g_map, 184usize, l517)?;
    l518 = 1114737i64;
    l519 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l520 = s_i32_0;
    ops::i64_store(vm, 0, l520, 0u32, l518)?;
    ops::i64_store(vm, 0, l520, 8u32, l519)?;
    vm.set_mapped_i32(g_map, 185usize, l520)?;
    l521 = 1114738i64;
    l522 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l523 = s_i32_0;
    ops::i64_store(vm, 0, l523, 0u32, l521)?;
    ops::i64_store(vm, 0, l523, 8u32, l522)?;
    vm.set_mapped_i32(g_map, 186usize, l523)?;
    l524 = 1114739i64;
    l525 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l526 = s_i32_0;
    ops::i64_store(vm, 0, l526, 0u32, l524)?;
    ops::i64_store(vm, 0, l526, 8u32, l525)?;
    vm.set_mapped_i32(g_map, 187usize, l526)?;
    l527 = 1114740i64;
    l528 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l529 = s_i32_0;
    ops::i64_store(vm, 0, l529, 0u32, l527)?;
    ops::i64_store(vm, 0, l529, 8u32, l528)?;
    vm.set_mapped_i32(g_map, 188usize, l529)?;
    l530 = 1114741i64;
    l531 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l532 = s_i32_0;
    ops::i64_store(vm, 0, l532, 0u32, l530)?;
    ops::i64_store(vm, 0, l532, 8u32, l531)?;
    vm.set_mapped_i32(g_map, 189usize, l532)?;
    l533 = 1114742i64;
    l534 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l535 = s_i32_0;
    ops::i64_store(vm, 0, l535, 0u32, l533)?;
    ops::i64_store(vm, 0, l535, 8u32, l534)?;
    vm.set_mapped_i32(g_map, 190usize, l535)?;
    l536 = 1114743i64;
    l537 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l538 = s_i32_0;
    ops::i64_store(vm, 0, l538, 0u32, l536)?;
    ops::i64_store(vm, 0, l538, 8u32, l537)?;
    vm.set_mapped_i32(g_map, 191usize, l538)?;
    l539 = 1114744i64;
    l540 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l541 = s_i32_0;
    ops::i64_store(vm, 0, l541, 0u32, l539)?;
    ops::i64_store(vm, 0, l541, 8u32, l540)?;
    vm.set_mapped_i32(g_map, 192usize, l541)?;
    l542 = 1114745i64;
    l543 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l544 = s_i32_0;
    ops::i64_store(vm, 0, l544, 0u32, l542)?;
    ops::i64_store(vm, 0, l544, 8u32, l543)?;
    vm.set_mapped_i32(g_map, 193usize, l544)?;
    l545 = 1114746i64;
    l546 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l547 = s_i32_0;
    ops::i64_store(vm, 0, l547, 0u32, l545)?;
    ops::i64_store(vm, 0, l547, 8u32, l546)?;
    vm.set_mapped_i32(g_map, 194usize, l547)?;
    l548 = 1114747i64;
    l549 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l550 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l550, 0u32, l548)?;
    ops::i64_store(vm, 0, l550, 8u32, l549)?;
    vm.set_mapped_i32(g_map, 195usize, l550)?;
    l551 = 1114748i64;
    l552 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l553 = s_i32_0;
    ops::i64_store(vm, 0, l553, 0u32, l551)?;
    ops::i64_store(vm, 0, l553, 8u32, l552)?;
    vm.set_mapped_i32(g_map, 196usize, l553)?;
    l554 = 1114749i64;
    l555 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l556 = s_i32_0;
    ops::i64_store(vm, 0, l556, 0u32, l554)?;
    ops::i64_store(vm, 0, l556, 8u32, l555)?;
    vm.set_mapped_i32(g_map, 197usize, l556)?;
    l557 = 1114750i64;
    l558 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l559 = s_i32_0;
    ops::i64_store(vm, 0, l559, 0u32, l557)?;
    ops::i64_store(vm, 0, l559, 8u32, l558)?;
    vm.set_mapped_i32(g_map, 198usize, l559)?;
    l560 = 1114751i64;
    l561 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l562 = s_i32_0;
    ops::i64_store(vm, 0, l562, 0u32, l560)?;
    ops::i64_store(vm, 0, l562, 8u32, l561)?;
    vm.set_mapped_i32(g_map, 199usize, l562)?;
    l563 = 1114752i64;
    l564 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l565 = s_i32_0;
    ops::i64_store(vm, 0, l565, 0u32, l563)?;
    ops::i64_store(vm, 0, l565, 8u32, l564)?;
    vm.set_mapped_i32(g_map, 200usize, l565)?;
    l566 = 1114753i64;
    l567 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l568 = s_i32_0;
    ops::i64_store(vm, 0, l568, 0u32, l566)?;
    ops::i64_store(vm, 0, l568, 8u32, l567)?;
    vm.set_mapped_i32(g_map, 201usize, l568)?;
    l569 = 1114754i64;
    l570 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l571 = s_i32_0;
    ops::i64_store(vm, 0, l571, 0u32, l569)?;
    ops::i64_store(vm, 0, l571, 8u32, l570)?;
    vm.set_mapped_i32(g_map, 202usize, l571)?;
    l572 = 1114755i64;
    l573 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l574 = s_i32_0;
    ops::i64_store(vm, 0, l574, 0u32, l572)?;
    ops::i64_store(vm, 0, l574, 8u32, l573)?;
    vm.set_mapped_i32(g_map, 203usize, l574)?;
    l575 = 1114756i64;
    l576 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l577 = s_i32_0;
    ops::i64_store(vm, 0, l577, 0u32, l575)?;
    ops::i64_store(vm, 0, l577, 8u32, l576)?;
    vm.set_mapped_i32(g_map, 204usize, l577)?;
    l578 = 1114757i64;
    l579 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l580 = s_i32_0;
    ops::i64_store(vm, 0, l580, 0u32, l578)?;
    ops::i64_store(vm, 0, l580, 8u32, l579)?;
    vm.set_mapped_i32(g_map, 205usize, l580)?;
    l581 = 1114758i64;
    l582 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l583 = s_i32_0;
    ops::i64_store(vm, 0, l583, 0u32, l581)?;
    ops::i64_store(vm, 0, l583, 8u32, l582)?;
    vm.set_mapped_i32(g_map, 206usize, l583)?;
    l584 = 1114759i64;
    l585 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l586 = s_i32_0;
    ops::i64_store(vm, 0, l586, 0u32, l584)?;
    ops::i64_store(vm, 0, l586, 8u32, l585)?;
    vm.set_mapped_i32(g_map, 207usize, l586)?;
    l587 = 1115015i64;
    l588 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l589 = s_i32_0;
    ops::i64_store(vm, 0, l589, 0u32, l587)?;
    ops::i64_store(vm, 0, l589, 8u32, l588)?;
    vm.set_mapped_i32(g_map, 208usize, l589)?;
    l590 = 1115271i64;
    l591 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l592 = s_i32_0;
    ops::i64_store(vm, 0, l592, 0u32, l590)?;
    ops::i64_store(vm, 0, l592, 8u32, l591)?;
    vm.set_mapped_i32(g_map, 209usize, l592)?;
    l593 = 1115527i64;
    l594 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l595 = s_i32_0;
    ops::i64_store(vm, 0, l595, 0u32, l593)?;
    ops::i64_store(vm, 0, l595, 8u32, l594)?;
    vm.set_mapped_i32(g_map, 210usize, l595)?;
    l596 = 1115783i64;
    l597 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l598 = s_i32_0;
    ops::i64_store(vm, 0, l598, 0u32, l596)?;
    ops::i64_store(vm, 0, l598, 8u32, l597)?;
    vm.set_mapped_i32(g_map, 211usize, l598)?;
    l599 = 1116039i64;
    l600 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l601 = s_i32_0;
    ops::i64_store(vm, 0, l601, 0u32, l599)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l601, 8u32, l600)?;
    vm.set_mapped_i32(g_map, 212usize, l601)?;
    l602 = 1116040i64;
    l603 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l604 = s_i32_0;
    ops::i64_store(vm, 0, l604, 0u32, l602)?;
    ops::i64_store(vm, 0, l604, 8u32, l603)?;
    vm.set_mapped_i32(g_map, 213usize, l604)?;
    l605 = 1116048i64;
    l606 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l607 = s_i32_0;
    ops::i64_store(vm, 0, l607, 0u32, l605)?;
    ops::i64_store(vm, 0, l607, 8u32, l606)?;
    vm.set_mapped_i32(g_map, 214usize, l607)?;
    l608 = 1116049i64;
    l609 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l610 = s_i32_0;
    ops::i64_store(vm, 0, l610, 0u32, l608)?;
    ops::i64_store(vm, 0, l610, 8u32, l609)?;
    vm.set_mapped_i32(g_map, 215usize, l610)?;
    l611 = 1116050i64;
    l612 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l613 = s_i32_0;
    ops::i64_store(vm, 0, l613, 0u32, l611)?;
    ops::i64_store(vm, 0, l613, 8u32, l612)?;
    vm.set_mapped_i32(g_map, 216usize, l613)?;
    l614 = 1116051i64;
    l615 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l616 = s_i32_0;
    ops::i64_store(vm, 0, l616, 0u32, l614)?;
    ops::i64_store(vm, 0, l616, 8u32, l615)?;
    vm.set_mapped_i32(g_map, 217usize, l616)?;
    l617 = 1116052i64;
    l618 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l619 = s_i32_0;
    ops::i64_store(vm, 0, l619, 0u32, l617)?;
    ops::i64_store(vm, 0, l619, 8u32, l618)?;
    vm.set_mapped_i32(g_map, 218usize, l619)?;
    l620 = 1116053i64;
    l621 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l622 = s_i32_0;
    ops::i64_store(vm, 0, l622, 0u32, l620)?;
    ops::i64_store(vm, 0, l622, 8u32, l621)?;
    vm.set_mapped_i32(g_map, 219usize, l622)?;
    l623 = 1116054i64;
    l624 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l625 = s_i32_0;
    ops::i64_store(vm, 0, l625, 0u32, l623)?;
    ops::i64_store(vm, 0, l625, 8u32, l624)?;
    vm.set_mapped_i32(g_map, 220usize, l625)?;
    l626 = 1116304i64;
    l627 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l628 = s_i32_0;
    ops::i64_store(vm, 0, l628, 0u32, l626)?;
    ops::i64_store(vm, 0, l628, 8u32, l627)?;
    vm.set_mapped_i32(g_map, 221usize, l628)?;
    l629 = 1116305i64;
    l630 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l631 = s_i32_0;
    ops::i64_store(vm, 0, l631, 0u32, l629)?;
    ops::i64_store(vm, 0, l631, 8u32, l630)?;
    vm.set_mapped_i32(g_map, 222usize, l631)?;
    l632 = 1116306i64;
    l633 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l634 = s_i32_0;
    ops::i64_store(vm, 0, l634, 0u32, l632)?;
    ops::i64_store(vm, 0, l634, 8u32, l633)?;
    vm.set_mapped_i32(g_map, 223usize, l634)?;
    l635 = 1116307i64;
    l636 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l637 = s_i32_0;
    ops::i64_store(vm, 0, l637, 0u32, l635)?;
    ops::i64_store(vm, 0, l637, 8u32, l636)?;
    vm.set_mapped_i32(g_map, 224usize, l637)?;
    l638 = 1116308i64;
    l639 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l640 = s_i32_0;
    ops::i64_store(vm, 0, l640, 0u32, l638)?;
    ops::i64_store(vm, 0, l640, 8u32, l639)?;
    vm.set_mapped_i32(g_map, 225usize, l640)?;
    l641 = 1116309i64;
    l642 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l643 = s_i32_0;
    ops::i64_store(vm, 0, l643, 0u32, l641)?;
    ops::i64_store(vm, 0, l643, 8u32, l642)?;
    vm.set_mapped_i32(g_map, 226usize, l643)?;
    l644 = 1116310i64;
    l645 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l646 = s_i32_0;
    ops::i64_store(vm, 0, l646, 0u32, l644)?;
    ops::i64_store(vm, 0, l646, 8u32, l645)?;
    vm.set_mapped_i32(g_map, 227usize, l646)?;
    l647 = 1116311i64;
    l648 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l649 = s_i32_0;
    ops::i64_store(vm, 0, l649, 0u32, l647)?;
    ops::i64_store(vm, 0, l649, 8u32, l648)?;
    vm.set_mapped_i32(g_map, 228usize, l649)?;
    l650 = 1116312i64;
    l651 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l652 = s_i32_0;
    ops::i64_store(vm, 0, l652, 0u32, l650)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l652, 8u32, l651)?;
    vm.set_mapped_i32(g_map, 229usize, l652)?;
    l653 = 1116313i64;
    l654 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l655 = s_i32_0;
    ops::i64_store(vm, 0, l655, 0u32, l653)?;
    ops::i64_store(vm, 0, l655, 8u32, l654)?;
    vm.set_mapped_i32(g_map, 230usize, l655)?;
    l656 = 1116314i64;
    l657 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l658 = s_i32_0;
    ops::i64_store(vm, 0, l658, 0u32, l656)?;
    ops::i64_store(vm, 0, l658, 8u32, l657)?;
    vm.set_mapped_i32(g_map, 231usize, l658)?;
    l659 = 1116315i64;
    l660 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l661 = s_i32_0;
    ops::i64_store(vm, 0, l661, 0u32, l659)?;
    ops::i64_store(vm, 0, l661, 8u32, l660)?;
    vm.set_mapped_i32(g_map, 232usize, l661)?;
    l662 = 1116316i64;
    l663 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l664 = s_i32_0;
    ops::i64_store(vm, 0, l664, 0u32, l662)?;
    ops::i64_store(vm, 0, l664, 8u32, l663)?;
    vm.set_mapped_i32(g_map, 233usize, l664)?;
    l665 = 1116317i64;
    l666 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l667 = s_i32_0;
    ops::i64_store(vm, 0, l667, 0u32, l665)?;
    ops::i64_store(vm, 0, l667, 8u32, l666)?;
    vm.set_mapped_i32(g_map, 234usize, l667)?;
    l668 = 1116318i64;
    l669 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l670 = s_i32_0;
    ops::i64_store(vm, 0, l670, 0u32, l668)?;
    ops::i64_store(vm, 0, l670, 8u32, l669)?;
    vm.set_mapped_i32(g_map, 235usize, l670)?;
    l671 = 1116319i64;
    l672 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l673 = s_i32_0;
    ops::i64_store(vm, 0, l673, 0u32, l671)?;
    ops::i64_store(vm, 0, l673, 8u32, l672)?;
    vm.set_mapped_i32(g_map, 236usize, l673)?;
    l674 = 1116320i64;
    l675 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l676 = s_i32_0;
    ops::i64_store(vm, 0, l676, 0u32, l674)?;
    ops::i64_store(vm, 0, l676, 8u32, l675)?;
    vm.set_mapped_i32(g_map, 237usize, l676)?;
    l677 = 1116321i64;
    l678 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l679 = s_i32_0;
    ops::i64_store(vm, 0, l679, 0u32, l677)?;
    ops::i64_store(vm, 0, l679, 8u32, l678)?;
    vm.set_mapped_i32(g_map, 238usize, l679)?;
    l680 = 1116322i64;
    l681 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l682 = s_i32_0;
    ops::i64_store(vm, 0, l682, 0u32, l680)?;
    ops::i64_store(vm, 0, l682, 8u32, l681)?;
    vm.set_mapped_i32(g_map, 239usize, l682)?;
    l683 = 1116323i64;
    l684 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l685 = s_i32_0;
    ops::i64_store(vm, 0, l685, 0u32, l683)?;
    ops::i64_store(vm, 0, l685, 8u32, l684)?;
    vm.set_mapped_i32(g_map, 240usize, l685)?;
    l686 = 1116324i64;
    l687 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l688 = s_i32_0;
    ops::i64_store(vm, 0, l688, 0u32, l686)?;
    ops::i64_store(vm, 0, l688, 8u32, l687)?;
    vm.set_mapped_i32(g_map, 241usize, l688)?;
    l689 = 1116325i64;
    l690 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l691 = s_i32_0;
    ops::i64_store(vm, 0, l691, 0u32, l689)?;
    ops::i64_store(vm, 0, l691, 8u32, l690)?;
    vm.set_mapped_i32(g_map, 242usize, l691)?;
    l692 = 1116326i64;
    l693 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l694 = s_i32_0;
    ops::i64_store(vm, 0, l694, 0u32, l692)?;
    ops::i64_store(vm, 0, l694, 8u32, l693)?;
    vm.set_mapped_i32(g_map, 243usize, l694)?;
    l695 = 1116327i64;
    l696 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l697 = s_i32_0;
    ops::i64_store(vm, 0, l697, 0u32, l695)?;
    ops::i64_store(vm, 0, l697, 8u32, l696)?;
    vm.set_mapped_i32(g_map, 244usize, l697)?;
    l698 = 1116328i64;
    l699 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l700 = s_i32_0;
    ops::i64_store(vm, 0, l700, 0u32, l698)?;
    ops::i64_store(vm, 0, l700, 8u32, l699)?;
    vm.set_mapped_i32(g_map, 245usize, l700)?;
    l701 = 1116329i64;
    l702 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l703 = s_i32_0;
    ops::i64_store(vm, 0, l703, 0u32, l701)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l703, 8u32, l702)?;
    vm.set_mapped_i32(g_map, 246usize, l703)?;
    l704 = 1116330i64;
    l705 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l706 = s_i32_0;
    ops::i64_store(vm, 0, l706, 0u32, l704)?;
    ops::i64_store(vm, 0, l706, 8u32, l705)?;
    vm.set_mapped_i32(g_map, 247usize, l706)?;
    l707 = 1116331i64;
    l708 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l709 = s_i32_0;
    ops::i64_store(vm, 0, l709, 0u32, l707)?;
    ops::i64_store(vm, 0, l709, 8u32, l708)?;
    vm.set_mapped_i32(g_map, 248usize, l709)?;
    l710 = 1116332i64;
    l711 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l712 = s_i32_0;
    ops::i64_store(vm, 0, l712, 0u32, l710)?;
    ops::i64_store(vm, 0, l712, 8u32, l711)?;
    vm.set_mapped_i32(g_map, 249usize, l712)?;
    l713 = 1116333i64;
    l714 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l715 = s_i32_0;
    ops::i64_store(vm, 0, l715, 0u32, l713)?;
    ops::i64_store(vm, 0, l715, 8u32, l714)?;
    vm.set_mapped_i32(g_map, 250usize, l715)?;
    l716 = 1116334i64;
    l717 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l718 = s_i32_0;
    ops::i64_store(vm, 0, l718, 0u32, l716)?;
    ops::i64_store(vm, 0, l718, 8u32, l717)?;
    vm.set_mapped_i32(g_map, 251usize, l718)?;
    l719 = 1116335i64;
    l720 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l721 = s_i32_0;
    ops::i64_store(vm, 0, l721, 0u32, l719)?;
    ops::i64_store(vm, 0, l721, 8u32, l720)?;
    vm.set_mapped_i32(g_map, 252usize, l721)?;
    l722 = 1116336i64;
    l723 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l724 = s_i32_0;
    ops::i64_store(vm, 0, l724, 0u32, l722)?;
    ops::i64_store(vm, 0, l724, 8u32, l723)?;
    vm.set_mapped_i32(g_map, 253usize, l724)?;
    l725 = 1116337i64;
    l726 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l727 = s_i32_0;
    ops::i64_store(vm, 0, l727, 0u32, l725)?;
    ops::i64_store(vm, 0, l727, 8u32, l726)?;
    vm.set_mapped_i32(g_map, 254usize, l727)?;
    l728 = 1116338i64;
    l729 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l730 = s_i32_0;
    ops::i64_store(vm, 0, l730, 0u32, l728)?;
    ops::i64_store(vm, 0, l730, 8u32, l729)?;
    vm.set_mapped_i32(g_map, 255usize, l730)?;
    l731 = 1116339i64;
    l732 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l733 = s_i32_0;
    ops::i64_store(vm, 0, l733, 0u32, l731)?;
    ops::i64_store(vm, 0, l733, 8u32, l732)?;
    vm.set_mapped_i32(g_map, 256usize, l733)?;
    l734 = 1116340i64;
    l735 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l736 = s_i32_0;
    ops::i64_store(vm, 0, l736, 0u32, l734)?;
    ops::i64_store(vm, 0, l736, 8u32, l735)?;
    vm.set_mapped_i32(g_map, 257usize, l736)?;
    l737 = 1116341i64;
    l738 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l739 = s_i32_0;
    ops::i64_store(vm, 0, l739, 0u32, l737)?;
    ops::i64_store(vm, 0, l739, 8u32, l738)?;
    vm.set_mapped_i32(g_map, 258usize, l739)?;
    l740 = 1116342i64;
    l741 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l742 = s_i32_0;
    ops::i64_store(vm, 0, l742, 0u32, l740)?;
    ops::i64_store(vm, 0, l742, 8u32, l741)?;
    vm.set_mapped_i32(g_map, 259usize, l742)?;
    l743 = 1116343i64;
    l744 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l745 = s_i32_0;
    ops::i64_store(vm, 0, l745, 0u32, l743)?;
    ops::i64_store(vm, 0, l745, 8u32, l744)?;
    vm.set_mapped_i32(g_map, 260usize, l745)?;
    l746 = 1116344i64;
    l747 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l748 = s_i32_0;
    ops::i64_store(vm, 0, l748, 0u32, l746)?;
    ops::i64_store(vm, 0, l748, 8u32, l747)?;
    vm.set_mapped_i32(g_map, 261usize, l748)?;
    l749 = 1116345i64;
    l750 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l751 = s_i32_0;
    ops::i64_store(vm, 0, l751, 0u32, l749)?;
    ops::i64_store(vm, 0, l751, 8u32, l750)?;
    vm.set_mapped_i32(g_map, 262usize, l751)?;
    l752 = 1116346i64;
    l753 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l754 = s_i32_0;
    ops::i64_store(vm, 0, l754, 0u32, l752)?;
    ops::i64_store(vm, 0, l754, 8u32, l753)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 263usize, l754)?;
    l755 = 1116347i64;
    l756 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l757 = s_i32_0;
    ops::i64_store(vm, 0, l757, 0u32, l755)?;
    ops::i64_store(vm, 0, l757, 8u32, l756)?;
    vm.set_mapped_i32(g_map, 264usize, l757)?;
    l758 = 1116348i64;
    l759 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l760 = s_i32_0;
    ops::i64_store(vm, 0, l760, 0u32, l758)?;
    ops::i64_store(vm, 0, l760, 8u32, l759)?;
    vm.set_mapped_i32(g_map, 265usize, l760)?;
    l761 = 1116349i64;
    l762 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l763 = s_i32_0;
    ops::i64_store(vm, 0, l763, 0u32, l761)?;
    ops::i64_store(vm, 0, l763, 8u32, l762)?;
    vm.set_mapped_i32(g_map, 266usize, l763)?;
    l764 = 1116350i64;
    l765 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l766 = s_i32_0;
    ops::i64_store(vm, 0, l766, 0u32, l764)?;
    ops::i64_store(vm, 0, l766, 8u32, l765)?;
    vm.set_mapped_i32(g_map, 267usize, l766)?;
    l767 = 1116351i64;
    l768 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l769 = s_i32_0;
    ops::i64_store(vm, 0, l769, 0u32, l767)?;
    ops::i64_store(vm, 0, l769, 8u32, l768)?;
    vm.set_mapped_i32(g_map, 268usize, l769)?;
    l770 = 1116352i64;
    l771 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l772 = s_i32_0;
    ops::i64_store(vm, 0, l772, 0u32, l770)?;
    ops::i64_store(vm, 0, l772, 8u32, l771)?;
    vm.set_mapped_i32(g_map, 269usize, l772)?;
    l773 = 1116353i64;
    l774 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l775 = s_i32_0;
    ops::i64_store(vm, 0, l775, 0u32, l773)?;
    ops::i64_store(vm, 0, l775, 8u32, l774)?;
    vm.set_mapped_i32(g_map, 270usize, l775)?;
    l776 = 1116354i64;
    l777 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l778 = s_i32_0;
    ops::i64_store(vm, 0, l778, 0u32, l776)?;
    ops::i64_store(vm, 0, l778, 8u32, l777)?;
    vm.set_mapped_i32(g_map, 271usize, l778)?;
    l779 = 1116560i64;
    l780 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l781 = s_i32_0;
    ops::i64_store(vm, 0, l781, 0u32, l779)?;
    ops::i64_store(vm, 0, l781, 8u32, l780)?;
    vm.set_mapped_i32(g_map, 272usize, l781)?;
    l782 = 1116561i64;
    l783 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l784 = s_i32_0;
    ops::i64_store(vm, 0, l784, 0u32, l782)?;
    ops::i64_store(vm, 0, l784, 8u32, l783)?;
    vm.set_mapped_i32(g_map, 273usize, l784)?;
    l785 = 1116562i64;
    l786 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l787 = s_i32_0;
    ops::i64_store(vm, 0, l787, 0u32, l785)?;
    ops::i64_store(vm, 0, l787, 8u32, l786)?;
    vm.set_mapped_i32(g_map, 274usize, l787)?;
    l788 = 1116563i64;
    l789 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l790 = s_i32_0;
    ops::i64_store(vm, 0, l790, 0u32, l788)?;
    ops::i64_store(vm, 0, l790, 8u32, l789)?;
    vm.set_mapped_i32(g_map, 275usize, l790)?;
    l791 = 1116564i64;
    l792 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l793 = s_i32_0;
    ops::i64_store(vm, 0, l793, 0u32, l791)?;
    ops::i64_store(vm, 0, l793, 8u32, l792)?;
    vm.set_mapped_i32(g_map, 276usize, l793)?;
    l794 = 1116565i64;
    l795 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l796 = s_i32_0;
    ops::i64_store(vm, 0, l796, 0u32, l794)?;
    ops::i64_store(vm, 0, l796, 8u32, l795)?;
    vm.set_mapped_i32(g_map, 277usize, l796)?;
    l797 = 1116566i64;
    l798 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l799 = s_i32_0;
    ops::i64_store(vm, 0, l799, 0u32, l797)?;
    ops::i64_store(vm, 0, l799, 8u32, l798)?;
    vm.set_mapped_i32(g_map, 278usize, l799)?;
    l800 = 1116567i64;
    l801 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l802 = s_i32_0;
    ops::i64_store(vm, 0, l802, 0u32, l800)?;
    ops::i64_store(vm, 0, l802, 8u32, l801)?;
    vm.set_mapped_i32(g_map, 279usize, l802)?;
    l803 = 1116568i64;
    l804 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l805 = s_i32_0;
    ops::i64_store(vm, 0, l805, 0u32, l803)?;
    ops::i64_store(vm, 0, l805, 8u32, l804)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 280usize, l805)?;
    l806 = 1116569i64;
    l807 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l808 = s_i32_0;
    ops::i64_store(vm, 0, l808, 0u32, l806)?;
    ops::i64_store(vm, 0, l808, 8u32, l807)?;
    vm.set_mapped_i32(g_map, 281usize, l808)?;
    l809 = 1116570i64;
    l810 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l811 = s_i32_0;
    ops::i64_store(vm, 0, l811, 0u32, l809)?;
    ops::i64_store(vm, 0, l811, 8u32, l810)?;
    vm.set_mapped_i32(g_map, 282usize, l811)?;
    l812 = 1116571i64;
    l813 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l814 = s_i32_0;
    ops::i64_store(vm, 0, l814, 0u32, l812)?;
    ops::i64_store(vm, 0, l814, 8u32, l813)?;
    vm.set_mapped_i32(g_map, 283usize, l814)?;
    l815 = 1116624i64;
    l816 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l817 = s_i32_0;
    ops::i64_store(vm, 0, l817, 0u32, l815)?;
    ops::i64_store(vm, 0, l817, 8u32, l816)?;
    vm.set_mapped_i32(g_map, 284usize, l817)?;
    l818 = 1116625i64;
    l819 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l820 = s_i32_0;
    ops::i64_store(vm, 0, l820, 0u32, l818)?;
    ops::i64_store(vm, 0, l820, 8u32, l819)?;
    vm.set_mapped_i32(g_map, 285usize, l820)?;
    l821 = 1116626i64;
    l822 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l823 = s_i32_0;
    ops::i64_store(vm, 0, l823, 0u32, l821)?;
    ops::i64_store(vm, 0, l823, 8u32, l822)?;
    vm.set_mapped_i32(g_map, 286usize, l823)?;
    l824 = 1116627i64;
    l825 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l826 = s_i32_0;
    ops::i64_store(vm, 0, l826, 0u32, l824)?;
    ops::i64_store(vm, 0, l826, 8u32, l825)?;
    vm.set_mapped_i32(g_map, 287usize, l826)?;
    l827 = 1116628i64;
    l828 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l829 = s_i32_0;
    ops::i64_store(vm, 0, l829, 0u32, l827)?;
    ops::i64_store(vm, 0, l829, 8u32, l828)?;
    vm.set_mapped_i32(g_map, 288usize, l829)?;
    l830 = 1116629i64;
    l831 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l832 = s_i32_0;
    ops::i64_store(vm, 0, l832, 0u32, l830)?;
    ops::i64_store(vm, 0, l832, 8u32, l831)?;
    vm.set_mapped_i32(g_map, 289usize, l832)?;
    l833 = 1116630i64;
    l834 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l835 = s_i32_0;
    ops::i64_store(vm, 0, l835, 0u32, l833)?;
    ops::i64_store(vm, 0, l835, 8u32, l834)?;
    vm.set_mapped_i32(g_map, 290usize, l835)?;
    l836 = 1116631i64;
    l837 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l838 = s_i32_0;
    ops::i64_store(vm, 0, l838, 0u32, l836)?;
    ops::i64_store(vm, 0, l838, 8u32, l837)?;
    vm.set_mapped_i32(g_map, 291usize, l838)?;
    l839 = 1116632i64;
    l840 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l841 = s_i32_0;
    ops::i64_store(vm, 0, l841, 0u32, l839)?;
    ops::i64_store(vm, 0, l841, 8u32, l840)?;
    vm.set_mapped_i32(g_map, 292usize, l841)?;
    l842 = 1116633i64;
    l843 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l844 = s_i32_0;
    ops::i64_store(vm, 0, l844, 0u32, l842)?;
    ops::i64_store(vm, 0, l844, 8u32, l843)?;
    vm.set_mapped_i32(g_map, 293usize, l844)?;
    l845 = 1116634i64;
    l846 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l847 = s_i32_0;
    ops::i64_store(vm, 0, l847, 0u32, l845)?;
    ops::i64_store(vm, 0, l847, 8u32, l846)?;
    vm.set_mapped_i32(g_map, 294usize, l847)?;
    l848 = 1116635i64;
    l849 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l850 = s_i32_0;
    ops::i64_store(vm, 0, l850, 0u32, l848)?;
    ops::i64_store(vm, 0, l850, 8u32, l849)?;
    vm.set_mapped_i32(g_map, 295usize, l850)?;
    l851 = 1116636i64;
    l852 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l853 = s_i32_0;
    ops::i64_store(vm, 0, l853, 0u32, l851)?;
    ops::i64_store(vm, 0, l853, 8u32, l852)?;
    vm.set_mapped_i32(g_map, 296usize, l853)?;
    l854 = 1116637i64;
    l855 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l856 = s_i32_0;
    ops::i64_store(vm, 0, l856, 0u32, l854)?;
    ops::i64_store(vm, 0, l856, 8u32, l855)?;
    vm.set_mapped_i32(g_map, 297usize, l856)?;
    vm.deduct_1(host)?;
    l857 = 1116638i64;
    l858 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l859 = s_i32_0;
    ops::i64_store(vm, 0, l859, 0u32, l857)?;
    ops::i64_store(vm, 0, l859, 8u32, l858)?;
    vm.set_mapped_i32(g_map, 298usize, l859)?;
    l860 = 1116639i64;
    l861 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l862 = s_i32_0;
    ops::i64_store(vm, 0, l862, 0u32, l860)?;
    ops::i64_store(vm, 0, l862, 8u32, l861)?;
    vm.set_mapped_i32(g_map, 299usize, l862)?;
    l863 = 1116640i64;
    l864 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l865 = s_i32_0;
    ops::i64_store(vm, 0, l865, 0u32, l863)?;
    ops::i64_store(vm, 0, l865, 8u32, l864)?;
    vm.set_mapped_i32(g_map, 300usize, l865)?;
    l866 = 1116641i64;
    l867 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l868 = s_i32_0;
    ops::i64_store(vm, 0, l868, 0u32, l866)?;
    ops::i64_store(vm, 0, l868, 8u32, l867)?;
    vm.set_mapped_i32(g_map, 301usize, l868)?;
    l869 = 1116642i64;
    l870 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l871 = s_i32_0;
    ops::i64_store(vm, 0, l871, 0u32, l869)?;
    ops::i64_store(vm, 0, l871, 8u32, l870)?;
    vm.set_mapped_i32(g_map, 302usize, l871)?;
    l872 = 1116643i64;
    l873 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l874 = s_i32_0;
    ops::i64_store(vm, 0, l874, 0u32, l872)?;
    ops::i64_store(vm, 0, l874, 8u32, l873)?;
    vm.set_mapped_i32(g_map, 303usize, l874)?;
    l875 = 1116644i64;
    l876 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l877 = s_i32_0;
    ops::i64_store(vm, 0, l877, 0u32, l875)?;
    ops::i64_store(vm, 0, l877, 8u32, l876)?;
    vm.set_mapped_i32(g_map, 304usize, l877)?;
    l878 = 1116645i64;
    l879 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l880 = s_i32_0;
    ops::i64_store(vm, 0, l880, 0u32, l878)?;
    ops::i64_store(vm, 0, l880, 8u32, l879)?;
    vm.set_mapped_i32(g_map, 305usize, l880)?;
    l881 = 1116646i64;
    l882 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l883 = s_i32_0;
    ops::i64_store(vm, 0, l883, 0u32, l881)?;
    ops::i64_store(vm, 0, l883, 8u32, l882)?;
    vm.set_mapped_i32(g_map, 306usize, l883)?;
    l884 = 1116647i64;
    l885 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l886 = s_i32_0;
    ops::i64_store(vm, 0, l886, 0u32, l884)?;
    ops::i64_store(vm, 0, l886, 8u32, l885)?;
    vm.set_mapped_i32(g_map, 307usize, l886)?;
    l887 = 1116648i64;
    l888 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l889 = s_i32_0;
    ops::i64_store(vm, 0, l889, 0u32, l887)?;
    ops::i64_store(vm, 0, l889, 8u32, l888)?;
    vm.set_mapped_i32(g_map, 308usize, l889)?;
    l890 = 1116649i64;
    l891 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l892 = s_i32_0;
    ops::i64_store(vm, 0, l892, 0u32, l890)?;
    ops::i64_store(vm, 0, l892, 8u32, l891)?;
    vm.set_mapped_i32(g_map, 309usize, l892)?;
    l893 = 1116650i64;
    l894 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l895 = s_i32_0;
    ops::i64_store(vm, 0, l895, 0u32, l893)?;
    ops::i64_store(vm, 0, l895, 8u32, l894)?;
    vm.set_mapped_i32(g_map, 310usize, l895)?;
    l896 = 1116651i64;
    l897 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l898 = s_i32_0;
    ops::i64_store(vm, 0, l898, 0u32, l896)?;
    ops::i64_store(vm, 0, l898, 8u32, l897)?;
    vm.set_mapped_i32(g_map, 311usize, l898)?;
    l899 = 1116652i64;
    l900 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l901 = s_i32_0;
    ops::i64_store(vm, 0, l901, 0u32, l899)?;
    ops::i64_store(vm, 0, l901, 8u32, l900)?;
    vm.set_mapped_i32(g_map, 312usize, l901)?;
    l902 = 1116653i64;
    l903 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l904 = s_i32_0;
    ops::i64_store(vm, 0, l904, 0u32, l902)?;
    ops::i64_store(vm, 0, l904, 8u32, l903)?;
    vm.set_mapped_i32(g_map, 313usize, l904)?;
    l905 = 1116654i64;
    l906 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l907 = s_i32_0;
    ops::i64_store(vm, 0, l907, 0u32, l905)?;
    ops::i64_store(vm, 0, l907, 8u32, l906)?;
    vm.set_mapped_i32(g_map, 314usize, l907)?;
    vm.deduct_1(host)?;
    l908 = 1116655i64;
    l909 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l910 = s_i32_0;
    ops::i64_store(vm, 0, l910, 0u32, l908)?;
    ops::i64_store(vm, 0, l910, 8u32, l909)?;
    vm.set_mapped_i32(g_map, 315usize, l910)?;
    l911 = 1116656i64;
    l912 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l913 = s_i32_0;
    ops::i64_store(vm, 0, l913, 0u32, l911)?;
    ops::i64_store(vm, 0, l913, 8u32, l912)?;
    vm.set_mapped_i32(g_map, 316usize, l913)?;
    l914 = 1116657i64;
    l915 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l916 = s_i32_0;
    ops::i64_store(vm, 0, l916, 0u32, l914)?;
    ops::i64_store(vm, 0, l916, 8u32, l915)?;
    vm.set_mapped_i32(g_map, 317usize, l916)?;
    l917 = 1116658i64;
    l918 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l919 = s_i32_0;
    ops::i64_store(vm, 0, l919, 0u32, l917)?;
    ops::i64_store(vm, 0, l919, 8u32, l918)?;
    vm.set_mapped_i32(g_map, 318usize, l919)?;
    l920 = 1116659i64;
    l921 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l922 = s_i32_0;
    ops::i64_store(vm, 0, l922, 0u32, l920)?;
    ops::i64_store(vm, 0, l922, 8u32, l921)?;
    vm.set_mapped_i32(g_map, 319usize, l922)?;
    l923 = 1116660i64;
    l924 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l925 = s_i32_0;
    ops::i64_store(vm, 0, l925, 0u32, l923)?;
    ops::i64_store(vm, 0, l925, 8u32, l924)?;
    vm.set_mapped_i32(g_map, 320usize, l925)?;
    l926 = 1116661i64;
    l927 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l928 = s_i32_0;
    ops::i64_store(vm, 0, l928, 0u32, l926)?;
    ops::i64_store(vm, 0, l928, 8u32, l927)?;
    vm.set_mapped_i32(g_map, 321usize, l928)?;
    l929 = 1116662i64;
    l930 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l931 = s_i32_0;
    ops::i64_store(vm, 0, l931, 0u32, l929)?;
    ops::i64_store(vm, 0, l931, 8u32, l930)?;
    vm.set_mapped_i32(g_map, 322usize, l931)?;
    l932 = 1116663i64;
    l933 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l934 = s_i32_0;
    ops::i64_store(vm, 0, l934, 0u32, l932)?;
    ops::i64_store(vm, 0, l934, 8u32, l933)?;
    vm.set_mapped_i32(g_map, 323usize, l934)?;
    l935 = 1116664i64;
    l936 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l937 = s_i32_0;
    ops::i64_store(vm, 0, l937, 0u32, l935)?;
    ops::i64_store(vm, 0, l937, 8u32, l936)?;
    vm.set_mapped_i32(g_map, 324usize, l937)?;
    l938 = 1116665i64;
    l939 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l940 = s_i32_0;
    ops::i64_store(vm, 0, l940, 0u32, l938)?;
    ops::i64_store(vm, 0, l940, 8u32, l939)?;
    vm.set_mapped_i32(g_map, 325usize, l940)?;
    l941 = 1116666i64;
    l942 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l943 = s_i32_0;
    ops::i64_store(vm, 0, l943, 0u32, l941)?;
    ops::i64_store(vm, 0, l943, 8u32, l942)?;
    vm.set_mapped_i32(g_map, 326usize, l943)?;
    l944 = 1116667i64;
    l945 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l946 = s_i32_0;
    ops::i64_store(vm, 0, l946, 0u32, l944)?;
    ops::i64_store(vm, 0, l946, 8u32, l945)?;
    vm.set_mapped_i32(g_map, 327usize, l946)?;
    l947 = 1116668i64;
    l948 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l949 = s_i32_0;
    ops::i64_store(vm, 0, l949, 0u32, l947)?;
    ops::i64_store(vm, 0, l949, 8u32, l948)?;
    vm.set_mapped_i32(g_map, 328usize, l949)?;
    l950 = 1116669i64;
    l951 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l952 = s_i32_0;
    ops::i64_store(vm, 0, l952, 0u32, l950)?;
    ops::i64_store(vm, 0, l952, 8u32, l951)?;
    vm.set_mapped_i32(g_map, 329usize, l952)?;
    l953 = 1116670i64;
    l954 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l955 = s_i32_0;
    ops::i64_store(vm, 0, l955, 0u32, l953)?;
    ops::i64_store(vm, 0, l955, 8u32, l954)?;
    vm.set_mapped_i32(g_map, 330usize, l955)?;
    l956 = 1116671i64;
    l957 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l958 = s_i32_0;
    ops::i64_store(vm, 0, l958, 0u32, l956)?;
    ops::i64_store(vm, 0, l958, 8u32, l957)?;
    vm.set_mapped_i32(g_map, 331usize, l958)?;
    l959 = 1116672i64;
    vm.deduct_1(host)?;
    l960 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l961 = s_i32_0;
    ops::i64_store(vm, 0, l961, 0u32, l959)?;
    ops::i64_store(vm, 0, l961, 8u32, l960)?;
    vm.set_mapped_i32(g_map, 332usize, l961)?;
    l962 = 1116673i64;
    l963 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l964 = s_i32_0;
    ops::i64_store(vm, 0, l964, 0u32, l962)?;
    ops::i64_store(vm, 0, l964, 8u32, l963)?;
    vm.set_mapped_i32(g_map, 333usize, l964)?;
    l965 = 1116674i64;
    l966 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l967 = s_i32_0;
    ops::i64_store(vm, 0, l967, 0u32, l965)?;
    ops::i64_store(vm, 0, l967, 8u32, l966)?;
    vm.set_mapped_i32(g_map, 334usize, l967)?;
    l968 = 1116675i64;
    l969 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l970 = s_i32_0;
    ops::i64_store(vm, 0, l970, 0u32, l968)?;
    ops::i64_store(vm, 0, l970, 8u32, l969)?;
    vm.set_mapped_i32(g_map, 335usize, l970)?;
    l971 = 1116676i64;
    l972 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l973 = s_i32_0;
    ops::i64_store(vm, 0, l973, 0u32, l971)?;
    ops::i64_store(vm, 0, l973, 8u32, l972)?;
    vm.set_mapped_i32(g_map, 336usize, l973)?;
    l974 = 1116677i64;
    l975 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l976 = s_i32_0;
    ops::i64_store(vm, 0, l976, 0u32, l974)?;
    ops::i64_store(vm, 0, l976, 8u32, l975)?;
    vm.set_mapped_i32(g_map, 337usize, l976)?;
    l977 = 1116678i64;
    l978 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l979 = s_i32_0;
    ops::i64_store(vm, 0, l979, 0u32, l977)?;
    ops::i64_store(vm, 0, l979, 8u32, l978)?;
    vm.set_mapped_i32(g_map, 338usize, l979)?;
    l980 = 1116679i64;
    l981 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l982 = s_i32_0;
    ops::i64_store(vm, 0, l982, 0u32, l980)?;
    ops::i64_store(vm, 0, l982, 8u32, l981)?;
    vm.set_mapped_i32(g_map, 339usize, l982)?;
    l983 = 1116680i64;
    l984 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l985 = s_i32_0;
    ops::i64_store(vm, 0, l985, 0u32, l983)?;
    ops::i64_store(vm, 0, l985, 8u32, l984)?;
    vm.set_mapped_i32(g_map, 340usize, l985)?;
    l986 = 1116681i64;
    l987 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l988 = s_i32_0;
    ops::i64_store(vm, 0, l988, 0u32, l986)?;
    ops::i64_store(vm, 0, l988, 8u32, l987)?;
    vm.set_mapped_i32(g_map, 341usize, l988)?;
    l989 = 1116682i64;
    l990 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l991 = s_i32_0;
    ops::i64_store(vm, 0, l991, 0u32, l989)?;
    ops::i64_store(vm, 0, l991, 8u32, l990)?;
    vm.set_mapped_i32(g_map, 342usize, l991)?;
    l992 = 1116683i64;
    l993 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l994 = s_i32_0;
    ops::i64_store(vm, 0, l994, 0u32, l992)?;
    ops::i64_store(vm, 0, l994, 8u32, l993)?;
    vm.set_mapped_i32(g_map, 343usize, l994)?;
    l995 = 1116684i64;
    l996 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l997 = s_i32_0;
    ops::i64_store(vm, 0, l997, 0u32, l995)?;
    ops::i64_store(vm, 0, l997, 8u32, l996)?;
    vm.set_mapped_i32(g_map, 344usize, l997)?;
    l998 = 1116688i64;
    l999 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1000 = s_i32_0;
    ops::i64_store(vm, 0, l1000, 0u32, l998)?;
    ops::i64_store(vm, 0, l1000, 8u32, l999)?;
    vm.set_mapped_i32(g_map, 345usize, l1000)?;
    l1001 = 1116689i64;
    l1002 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1003 = s_i32_0;
    ops::i64_store(vm, 0, l1003, 0u32, l1001)?;
    ops::i64_store(vm, 0, l1003, 8u32, l1002)?;
    vm.set_mapped_i32(g_map, 346usize, l1003)?;
    l1004 = 1116690i64;
    l1005 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1006 = s_i32_0;
    ops::i64_store(vm, 0, l1006, 0u32, l1004)?;
    ops::i64_store(vm, 0, l1006, 8u32, l1005)?;
    vm.set_mapped_i32(g_map, 347usize, l1006)?;
    l1007 = 1116691i64;
    l1008 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1009 = s_i32_0;
    ops::i64_store(vm, 0, l1009, 0u32, l1007)?;
    ops::i64_store(vm, 0, l1009, 8u32, l1008)?;
    vm.set_mapped_i32(g_map, 348usize, l1009)?;
    l1010 = 1116692i64;
    vm.deduct_1(host)?;
    l1011 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1012 = s_i32_0;
    ops::i64_store(vm, 0, l1012, 0u32, l1010)?;
    ops::i64_store(vm, 0, l1012, 8u32, l1011)?;
    vm.set_mapped_i32(g_map, 349usize, l1012)?;
    l1013 = 1116693i64;
    l1014 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1015 = s_i32_0;
    ops::i64_store(vm, 0, l1015, 0u32, l1013)?;
    ops::i64_store(vm, 0, l1015, 8u32, l1014)?;
    vm.set_mapped_i32(g_map, 350usize, l1015)?;
    l1016 = 1116694i64;
    l1017 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1018 = s_i32_0;
    ops::i64_store(vm, 0, l1018, 0u32, l1016)?;
    ops::i64_store(vm, 0, l1018, 8u32, l1017)?;
    vm.set_mapped_i32(g_map, 351usize, l1018)?;
    l1019 = 1116695i64;
    l1020 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1021 = s_i32_0;
    ops::i64_store(vm, 0, l1021, 0u32, l1019)?;
    ops::i64_store(vm, 0, l1021, 8u32, l1020)?;
    vm.set_mapped_i32(g_map, 352usize, l1021)?;
    l1022 = 1116696i64;
    l1023 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1024 = s_i32_0;
    ops::i64_store(vm, 0, l1024, 0u32, l1022)?;
    ops::i64_store(vm, 0, l1024, 8u32, l1023)?;
    vm.set_mapped_i32(g_map, 353usize, l1024)?;
    l1025 = 1116697i64;
    l1026 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1027 = s_i32_0;
    ops::i64_store(vm, 0, l1027, 0u32, l1025)?;
    ops::i64_store(vm, 0, l1027, 8u32, l1026)?;
    vm.set_mapped_i32(g_map, 354usize, l1027)?;
    l1028 = 1116720i64;
    l1029 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1030 = s_i32_0;
    ops::i64_store(vm, 0, l1030, 0u32, l1028)?;
    ops::i64_store(vm, 0, l1030, 8u32, l1029)?;
    vm.set_mapped_i32(g_map, 355usize, l1030)?;
    l1031 = 1116721i64;
    l1032 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1033 = s_i32_0;
    ops::i64_store(vm, 0, l1033, 0u32, l1031)?;
    ops::i64_store(vm, 0, l1033, 8u32, l1032)?;
    vm.set_mapped_i32(g_map, 356usize, l1033)?;
    l1034 = 1116722i64;
    l1035 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1036 = s_i32_0;
    ops::i64_store(vm, 0, l1036, 0u32, l1034)?;
    ops::i64_store(vm, 0, l1036, 8u32, l1035)?;
    vm.set_mapped_i32(g_map, 357usize, l1036)?;
    l1037 = 1116723i64;
    l1038 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1039 = s_i32_0;
    ops::i64_store(vm, 0, l1039, 0u32, l1037)?;
    ops::i64_store(vm, 0, l1039, 8u32, l1038)?;
    vm.set_mapped_i32(g_map, 358usize, l1039)?;
    l1040 = 1116724i64;
    l1041 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1042 = s_i32_0;
    ops::i64_store(vm, 0, l1042, 0u32, l1040)?;
    ops::i64_store(vm, 0, l1042, 8u32, l1041)?;
    vm.set_mapped_i32(g_map, 359usize, l1042)?;
    l1043 = 1116725i64;
    l1044 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1045 = s_i32_0;
    ops::i64_store(vm, 0, l1045, 0u32, l1043)?;
    ops::i64_store(vm, 0, l1045, 8u32, l1044)?;
    vm.set_mapped_i32(g_map, 360usize, l1045)?;
    l1046 = 1116726i64;
    l1047 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1048 = s_i32_0;
    ops::i64_store(vm, 0, l1048, 0u32, l1046)?;
    ops::i64_store(vm, 0, l1048, 8u32, l1047)?;
    vm.set_mapped_i32(g_map, 361usize, l1048)?;
    l1049 = 1116727i64;
    l1050 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1051 = s_i32_0;
    ops::i64_store(vm, 0, l1051, 0u32, l1049)?;
    ops::i64_store(vm, 0, l1051, 8u32, l1050)?;
    vm.set_mapped_i32(g_map, 362usize, l1051)?;
    l1052 = 1116728i64;
    l1053 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1054 = s_i32_0;
    ops::i64_store(vm, 0, l1054, 0u32, l1052)?;
    ops::i64_store(vm, 0, l1054, 8u32, l1053)?;
    vm.set_mapped_i32(g_map, 363usize, l1054)?;
    l1055 = 1116784i64;
    l1056 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1057 = s_i32_0;
    ops::i64_store(vm, 0, l1057, 0u32, l1055)?;
    ops::i64_store(vm, 0, l1057, 8u32, l1056)?;
    vm.set_mapped_i32(g_map, 364usize, l1057)?;
    l1058 = 1116785i64;
    l1059 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1060 = s_i32_0;
    ops::i64_store(vm, 0, l1060, 0u32, l1058)?;
    ops::i64_store(vm, 0, l1060, 8u32, l1059)?;
    vm.set_mapped_i32(g_map, 365usize, l1060)?;
    l1061 = 1116786i64;
    l1062 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1063 = s_i32_0;
    ops::i64_store(vm, 0, l1063, 0u32, l1061)?;
    ops::i64_store(vm, 0, l1063, 8u32, l1062)?;
    vm.set_mapped_i32(g_map, 366usize, l1063)?;
    l1064 = 1116787i64;
    l1065 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1066 = s_i32_0;
    ops::i64_store(vm, 0, l1066, 0u32, l1064)?;
    ops::i64_store(vm, 0, l1066, 8u32, l1065)?;
    vm.set_mapped_i32(g_map, 367usize, l1066)?;
    l1067 = 1116788i64;
    l1068 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1069 = s_i32_0;
    ops::i64_store(vm, 0, l1069, 0u32, l1067)?;
    ops::i64_store(vm, 0, l1069, 8u32, l1068)?;
    vm.set_mapped_i32(g_map, 368usize, l1069)?;
    l1070 = 1116789i64;
    l1071 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1072 = s_i32_0;
    ops::i64_store(vm, 0, l1072, 0u32, l1070)?;
    ops::i64_store(vm, 0, l1072, 8u32, l1071)?;
    vm.set_mapped_i32(g_map, 369usize, l1072)?;
    l1073 = 1116790i64;
    l1074 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1075 = s_i32_0;
    ops::i64_store(vm, 0, l1075, 0u32, l1073)?;
    ops::i64_store(vm, 0, l1075, 8u32, l1074)?;
    vm.set_mapped_i32(g_map, 370usize, l1075)?;
    l1076 = 1116791i64;
    l1077 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1078 = s_i32_0;
    ops::i64_store(vm, 0, l1078, 0u32, l1076)?;
    ops::i64_store(vm, 0, l1078, 8u32, l1077)?;
    vm.set_mapped_i32(g_map, 371usize, l1078)?;
    l1079 = 1114226i64;
    l1080 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1081 = s_i32_0;
    ops::i64_store(vm, 0, l1081, 0u32, l1079)?;
    ops::i64_store(vm, 0, l1081, 8u32, l1080)?;
    vm.set_mapped_i32(g_map, 372usize, l1081)?;
    l1082 = 1114227i64;
    l1083 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1084 = s_i32_0;
    ops::i64_store(vm, 0, l1084, 0u32, l1082)?;
    ops::i64_store(vm, 0, l1084, 8u32, l1083)?;
    vm.set_mapped_i32(g_map, 373usize, l1084)?;
    l1085 = 1114364i64;
    l1086 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1087 = s_i32_0;
    ops::i64_store(vm, 0, l1087, 0u32, l1085)?;
    ops::i64_store(vm, 0, l1087, 8u32, l1086)?;
    vm.set_mapped_i32(g_map, 374usize, l1087)?;
    l1088 = 1114366i64;
    l1089 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1090 = s_i32_0;
    ops::i64_store(vm, 0, l1090, 0u32, l1088)?;
    ops::i64_store(vm, 0, l1090, 8u32, l1089)?;
    vm.set_mapped_i32(g_map, 375usize, l1090)?;
    l1091 = 1114416i64;
    l1092 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1093 = s_i32_0;
    ops::i64_store(vm, 0, l1093, 0u32, l1091)?;
    ops::i64_store(vm, 0, l1093, 8u32, l1092)?;
    vm.set_mapped_i32(g_map, 376usize, l1093)?;
    l1094 = 1114419i64;
    l1095 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1096 = s_i32_0;
    ops::i64_store(vm, 0, l1096, 0u32, l1094)?;
    ops::i64_store(vm, 0, l1096, 8u32, l1095)?;
    vm.set_mapped_i32(g_map, 377usize, l1096)?;
    l1097 = 1114760i64;
    l1098 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1099 = s_i32_0;
    ops::i64_store(vm, 0, l1099, 0u32, l1097)?;
    ops::i64_store(vm, 0, l1099, 8u32, l1098)?;
    vm.set_mapped_i32(g_map, 378usize, l1099)?;
    l1100 = 1114813i64;
    l1101 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1102 = s_i32_0;
    ops::i64_store(vm, 0, l1102, 0u32, l1100)?;
    ops::i64_store(vm, 0, l1102, 8u32, l1101)?;
    vm.set_mapped_i32(g_map, 379usize, l1102)?;
    l1103 = 1114824i64;
    l1104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1105 = s_i32_0;
    ops::i64_store(vm, 0, l1105, 0u32, l1103)?;
    ops::i64_store(vm, 0, l1105, 8u32, l1104)?;
    vm.set_mapped_i32(g_map, 380usize, l1105)?;
    l1106 = 1116848i64;
    l1107 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1108 = s_i32_0;
    ops::i64_store(vm, 0, l1108, 0u32, l1106)?;
    ops::i64_store(vm, 0, l1108, 8u32, l1107)?;
    vm.set_mapped_i32(g_map, 381usize, l1108)?;
    l1109 = 1114111i64;
    l1110 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1111 = s_i32_0;
    ops::i64_store(vm, 0, l1111, 0u32, l1109)?;
    ops::i64_store(vm, 0, l1111, 8u32, l1110)?;
    vm.set_mapped_i32(g_map, 382usize, l1111)?;
    l1112 = 55296i64;
    l1113 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1114 = s_i32_0;
    ops::i64_store(vm, 0, l1114, 0u32, l1112)?;
    ops::i64_store(vm, 0, l1114, 8u32, l1113)?;
    vm.set_mapped_i32(g_map, 383usize, l1114)?;
    l1115 = 57343i64;
    l1116 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1117 = s_i32_0;
    ops::i64_store(vm, 0, l1117, 0u32, l1115)?;
    ops::i64_store(vm, 0, l1117, 8u32, l1116)?;
    vm.set_mapped_i32(g_map, 384usize, l1117)?;
    l1118 = 0i64;
    l1119 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1120 = s_i32_0;
    ops::i64_store(vm, 0, l1120, 0u32, l1118)?;
    ops::i64_store(vm, 0, l1120, 8u32, l1119)?;
    vm.set_mapped_i32(g_map, 385usize, l1120)?;
    l1121 = 8589934592i64;
    l1122 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1123 = s_i32_0;
    ops::i64_store(vm, 0, l1123, 0u32, l1121)?;
    ops::i64_store(vm, 0, l1123, 8u32, l1122)?;
    vm.set_mapped_i32(g_map, 386usize, l1123)?;
    l1124 = 12884901887i64;
    l1125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1126 = s_i32_0;
    ops::i64_store(vm, 0, l1126, 0u32, l1124)?;
    ops::i64_store(vm, 0, l1126, 8u32, l1125)?;
    vm.set_mapped_i32(g_map, 387usize, l1126)?;
    l1127 = -1i64;
    l1128 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1129 = s_i32_0;
    ops::i64_store(vm, 0, l1129, 0u32, l1127)?;
    ops::i64_store(vm, 0, l1129, 8u32, l1128)?;
    vm.set_mapped_i32(g_map, 388usize, l1129)?;
    l1130 = 1114112i64;
    l1131 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1132 = s_i32_0;
    ops::i64_store(vm, 0, l1132, 0u32, l1130)?;
    ops::i64_store(vm, 0, l1132, 8u32, l1131)?;
    vm.set_mapped_i32(g_map, 389usize, l1132)?;
    l1133 = 2228224i64;
    l1134 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1135 = s_i32_0;
    ops::i64_store(vm, 0, l1135, 0u32, l1133)?;
    ops::i64_store(vm, 0, l1135, 8u32, l1134)?;
    vm.set_mapped_i32(g_map, 390usize, l1135)?;
    l1136 = 3342336i64;
    l1137 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1138 = s_i32_0;
    ops::i64_store(vm, 0, l1138, 0u32, l1136)?;
    ops::i64_store(vm, 0, l1138, 8u32, l1137)?;
    vm.set_mapped_i32(g_map, 391usize, l1138)?;
    l1139 = 1116039i64;
    l1140 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1141 = s_i32_0;
    ops::i64_store(vm, 0, l1141, 0u32, l1139)?;
    ops::i64_store(vm, 0, l1141, 8u32, l1140)?;
    vm.set_mapped_i32(g_map, 392usize, l1141)?;
    l1142 = 15i64;
    l1143 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1144 = s_i32_0;
    ops::i64_store(vm, 0, l1144, 0u32, l1142)?;
    ops::i64_store(vm, 0, l1144, 8u32, l1143)?;
    vm.set_mapped_i32(g_map, 393usize, l1144)?;
    return Ok(());
    }

}
